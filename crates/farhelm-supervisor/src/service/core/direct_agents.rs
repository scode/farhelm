//! Directly integrated agents' sessions: the lifecycle side of
//! `crate::direct_agent`. Starting a direct agent's agent host from a launch,
//! the launch record that fences that start, the runtime each running agent
//! gets (and the status watch that hints helms when it changes), ending an
//! agent host for Delete and Restart, a Restart that carries the transcript
//! into a fresh host, the conversation the agent reports over its protocol,
//! and the startup reclaim of orphaned agent hosts.
//!
//! Restart and in-place Replace share the stop, including the final
//! check under the input lock. Restart needs the transcript. Replace
//! reads the same host for its work status and undelivered messages.
//! [`OldChat`] keeps the host available through [`super::relaunch`] for
//! an undo. If the new process might be running, [`NewChat`] can only
//! reconnect to the replacement.
//!
//! The terminal-host counterparts are `host_launch` (start), `host_handover`
//! (keeping hosts across a supervisor restart), `host_restart` and
//! `host_reclaim`. A direct agent's session takes a different path through
//! each because its agent runs in an agent host, whose socket lives in
//! `<state>/agents/` and which speaks the agent host's protocol rather than
//! the terminal host's: none of the terminal clients can read it, and every
//! verb that touches the agent's host branches on the session kind's stream
//! (`AgentKind::stream_kind`) to come here.
//!
//! # The launch record
//!
//! A direct agent's start writes the same three-line record a terminal
//! host's does (R-RDTSP, before the first
//! stage is given its spec) under its own header, [`AGENT_RECORD_HEADER`].
//! The header is the only thing that tells a reader which socket directory
//! the recorded name is in, so a reader that knows only the terminal
//! format refuses the record instead of looking for the socket among the
//! terminal hosts (R-M9NRD, R-CKFZJ). Restart, Delete and the orphan reclaim read
//! both formats.
//!
//! The record is also how a launch whose row never got its address is found
//! again ("Recovering an unconfirmed launch" below): a crash or a failed
//! confirmation between the host's start and the row's `ConfirmRunning`
//! leaves a launching row with an empty address, and only the record names
//! the socket the host bound.
//!
//! # The runtime and its watch
//!
//! Every running direct agent has one runtime (`DirectAgentHandle`) on its
//! session entry, started at create, at Restart, by the reload that finds
//! an `agent_host` row (at its recorded address, or through its launch
//! record while the launch awaits confirmation), and by a keyed create retry
//! that finds such a launch. Beside it runs a watch of the runtime's status that
//! marks a `SessionsChanged` hint whenever something a session list shows
//! changes (status, failed run, `terminal_missing`, the YOLO latch, the
//! conversation), and nothing else. Activity time can move on every line of
//! a working agent (R-R1Z4Y), and a hint per line would refresh every helm
//! continuously.
//! The ticker dates activity and commits the conversation the agent reported
//! (`service::ticker`), as it does for terminals. It also saves the settled
//! model and effort for plain Restart. Those don't show in the listing.
//!
//! # Orderly stop
//!
//! A stopping supervisor closes every runtime ([`Supervisor::close_direct_agents`])
//! last, once it has waited for new windows to hold their version, beside
//! its final close of the terminal hosts (`stop_in_order`, R-4TAK1):
//! closing ends the runtime's connection and leaves the host running for the
//! next supervisor.
//! Every message the runtime sends is in an accepted checkpoint before
//! its bytes go out (R-650Q4). A prompt the viewer has already seen can
//! still be waiting for that checkpoint. The runtime saves outstanding
//! input before it lets go, within the same deadline as the close, and
//! leaves delivery and any later output to the next supervisor.
//! A runtime a create or Restart publishes after the stop has begun
//! is closed at publication instead ([`Supervisor::publishable_direct`]), as
//! `publishable` does for a terminal host's, and marked as closed for the
//! stop, so the hold wait still waits for its window (R-PZH2F).

use std::ffi::OsString;

use anyhow::Context as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use farhelm_proto::direct_agent::{DirectAgentOutput, NoticeKind};
use farhelm_proto::{AgentKind, FailedRun, SessionStatus, StreamKind};
use tracing::{info, warn};

use super::host_handover::{LaterLaunch, LaterLaunches, stand_for_later_launch};
use super::host_launch::{EndedStart, HostLeft, HostSpawnFailure, agent_host_child_env};
use super::relaunch::{self, NewAgent, OldAgent, Opening, RelaunchFailure, Started};
use super::replace::{NeedsCleanup, NeedsUnknownConsent, ReplaceRequest, Source};
use super::replace_start::FreshAgent;
use super::{
    FarhelmArgsMode, LaunchesClosed, PreparedLaunch, SessionEntry, ShellSource, Supervisor,
};
use crate::agent_kind::IntegrationSnapshot;
use crate::direct_agent::driver::LaunchPlan;
use crate::direct_agent::runtime::{
    CarriedRun, ClosingReading, DELETE_LOSS, HostRunUnread, KnownRun, Link, RuntimeConfig, Stopped,
    agent_client_problem, agent_connect_problem, agent_tag_problem, connect_cause,
    conversation_connect_error, conversation_read_error, read_host_run, request_cause,
};
use crate::direct_agent::transcript::{is_restart_separator, open_call_endings};
use crate::direct_agent::{DirectAgentHandle, DirectStatus};
use crate::hosts::agent_client::AgentConnection;
use crate::hosts::stop::{HostOutcome, StopLimits};
use crate::hosts::terminal::{Child, ProcessRoot, pin_child};
use crate::hosts::{
    AgentChildSpec, ClientDeadlines, ConnectError, DEFAULT_AGENT_JOURNAL_CAP, HostName,
    HostProcess, HostRole, HostTag, SpawnError,
};
use crate::launch::LaunchArtifacts;
use crate::recipe_credentials::{CODEX_ENDPOINT_TOKEN_ENV, RecipeCredentials};
use crate::service::session_hosts::{SessionRecord, read_session_record};
use crate::store::LastOutcome;
use crate::store::RelaunchClaim;

/// The notice a Restart puts below the transcript it carries into the new
/// agent host, which a viewer shows as the line between the two runs. The
/// text lives in the stream's crate, since the desktop app also reads it as
/// the start of the current run.
pub(crate) use farhelm_proto::direct_agent::RESTART_SEPARATOR;

// ---- The launch record -----------------------------------------------------------

/// The first line of a direct agent's launch record (module docs, "The
/// launch record"). A terminal host's record starts with
/// `farhelm launch host 1`; the two never share a header, so no reader
/// mistakes one host's socket directory for the other's.
pub(crate) const AGENT_RECORD_HEADER: &str = "farhelm launch agent-host 1";

/// Which agent-host socket a direct agent's launch binds, and which first
/// stage may still start it: written before that stage is given its spec,
/// removed once the host is confirmed ended or startup recognizes an
/// earlier boot (R-CKFZJ).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AgentLaunchRecord {
    /// The socket's name in the state directory's agent socket directory.
    pub(crate) socket: HostName,
    /// The first stage, pinned to its start identity.
    pub(crate) starter: HostProcess,
}

impl AgentLaunchRecord {
    /// The record's bytes: the header, `socket <name>` and
    /// `starter <pid> <start>`, the terminal record's lines under its own
    /// header.
    pub(crate) fn encode(&self) -> String {
        format!(
            "{AGENT_RECORD_HEADER}\nsocket {}\nstarter {} {}\n",
            self.socket, self.starter.pid, self.starter.start
        )
    }

    /// Read a record [`Self::encode`] wrote, refusing anything else.
    pub(crate) fn decode(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        if lines.next() != Some(AGENT_RECORD_HEADER) {
            return Err("it is not an agent launch record this build reads".into());
        }
        let socket = lines
            .next()
            .and_then(|line| line.strip_prefix("socket "))
            .and_then(HostName::parse)
            .ok_or("it names no socket")?;
        let (pid, start) = lines
            .next()
            .and_then(|line| line.strip_prefix("starter "))
            .and_then(|rest| rest.split_once(' '))
            .and_then(|(pid, start)| Some((pid.parse().ok()?, start.parse().ok()?)))
            .ok_or("it names no starter")?;
        if lines.next().is_some() {
            return Err("it has more than three lines".into());
        }
        Ok(Self {
            socket,
            starter: HostProcess { pid, start },
        })
    }

    /// Whether `text` is a record in this format (by its header alone), for
    /// a reader that holds both kinds of record in one directory.
    pub(crate) fn is_agent_record(text: &str) -> bool {
        text.lines().next() == Some(AGENT_RECORD_HEADER)
    }

    /// The socket's full path, in `state_dir`'s agent socket directory,
    /// spelled absolute as the spawn spells it, once that directory has
    /// passed the private-shape check ([`checked_agent_socket`]). Every
    /// reader of a record fences the recorded first stage and connects to
    /// this path next, so an error here means neither may happen.
    pub(crate) fn socket_in(&self, state_dir: &Path) -> anyhow::Result<PathBuf> {
        checked_agent_socket(state_dir, &self.socket)
    }
}

// ---- Finding an agent host's socket ----------------------------------------------

/// Agent host socket `name`'s path in `state_dir`'s agent socket directory,
/// spelled absolute as the spawn spells it (the verified signal compares
/// that spelling with the host's command line). Nothing is checked: a
/// caller about to contact the socket uses [`checked_agent_socket`]; the
/// runtime, which reconnects on its own, checks before each connection.
pub(crate) fn agent_socket_path(state_dir: &Path, name: &HostName) -> anyhow::Result<PathBuf> {
    let state_dir = std::path::absolute(state_dir)
        .map_err(|error| anyhow::Error::new(error).context("resolving the state directory"))?;
    Ok(name.socket_in(&crate::hosts::agents_dir(&state_dir)))
}

/// [`agent_socket_path`] for a caller that contacts the socket (or signals a
/// first stage recorded for it) next: `Err` when the agent socket directory
/// exists in a shape R-9Q4QD refuses, in which case nothing may be
/// contacted.
///
/// The one lookup every reader that contacts a direct agent's recorded
/// socket goes through ([`AgentLaunchRecord::socket_in`]), so the check
/// R-9K9QQ asks for before each contact is made in one place. The `Err` is
/// never absence (R-9K9QQ): a caller reports it as unresolved rather than
/// as a gone host. A missing directory is not refused: it holds no socket,
/// and the connection that follows finds the host gone.
pub(crate) fn checked_agent_socket(state_dir: &Path, name: &HostName) -> anyhow::Result<PathBuf> {
    let socket = agent_socket_path(state_dir, name)?;
    crate::hosts::check_agent_socket(&socket)
        .inspect_err(|error| warn!(socket = %socket.display(), %error, "refused agent socket"))
        .context("refusing to contact the agent process")?;
    Ok(socket)
}

/// The agent launch record at `path` when the file there is one:
/// `Ok(None)` when there is no file or it is a terminal host's record, an
/// error when it cannot be read or claims this format and does not parse.
pub(crate) async fn read_agent_launch_record(
    path: &Path,
) -> anyhow::Result<Option<AgentLaunchRecord>> {
    match tokio::fs::read_to_string(path).await {
        Ok(text) if AgentLaunchRecord::is_agent_record(&text) => AgentLaunchRecord::decode(&text)
            .map(Some)
            .map_err(|why| anyhow::anyhow!("the agent launch record {}: {why}", path.display())),
        Ok(_) => Ok(None),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(anyhow::Error::new(error)
            .context(format!("reading the launch record {}", path.display()))),
    }
}

// ---- Recovering an unconfirmed launch --------------------------------------------

/// Whether `row` is a direct agent's launch that may run but was never
/// confirmed: an `agent_host` row, still `Launching`, with no address.
///
/// An empty address alone means only "not confirmed" (R-HSF8C). A retained
/// create refusal has one too, under `Error`, and so does a launch a reboot
/// interrupted, under `Interrupted`; neither has a host to find. A row with
/// an address is a confirmed launch, including the previous run's address a
/// definitively failed Restart restored, and is found at that address, never
/// through a launch record (R-HQJ57). A row the reload moved to a later launch
/// awaits confirmation too ([`bring_up_to_date`]); one that only stands for a
/// later launch it could not read has the same shape in memory, and its
/// caller has to leave it out.
pub(super) fn awaits_confirmation(row: &crate::store::StoredSession) -> bool {
    row.terminal_kind == crate::store::TerminalKind::AgentHost
        && row.terminal_address.is_empty()
        && row.outcome == crate::store::LastOutcome::Launching
}

/// An agent host found at the socket a launch record names, carrying the
/// tag of exactly that session's launch.
#[derive(Debug, Clone)]
pub(super) struct RecordedHost {
    /// The socket's name, which confirming the launch records as the row's
    /// address.
    pub(super) name: HostName,
    /// The socket's full path, spelled absolute as a runtime's is.
    pub(super) socket: PathBuf,
}

/// What a session's launch record of one generation leads to
/// ([`find_recorded_launch_host`]).
#[derive(Debug)]
pub(super) enum RecordedLaunchHost {
    /// No record: no start of that launch was ever given its spec, since
    /// the record is written first (R-RDTSP).
    NoRecord,
    /// The record's first stage is gone and nothing serves its socket: the
    /// client's verdict, which waits out any process still naming the
    /// socket (R-02JKD).
    Gone,
    /// A host at the recorded socket whose tag names exactly this session
    /// and launch generation. Only [`Self::for_agent`] also checks whose
    /// conversation the host holds.
    Matched(RecordedHost, HostRole),
    /// Anything that cannot be settled: an unreadable record, a terminal
    /// that could still be running, a socket a runtime holds, a socket directory the
    /// check refuses or cannot read (R-9K9QQ), a first stage that cannot be
    /// confirmed ended, a host that does not answer usefully, or one whose
    /// tag names another session or launch. Never absence.
    Unresolved(anyhow::Error),
}

impl RecordedLaunchHost {
    /// Check before confirming an address or moving a restored row (R-1PMHJ).
    /// A different agent still has a live host, so it rules out an older
    /// launch. A Create retry looking only for evidence of launch zero and
    /// an Error row checking for absence don't need this restriction.
    fn for_agent(self, expected: Option<&str>) -> Self {
        match self {
            Self::Matched(_, role) if !role.is_agent_instance(expected) => {
                Self::Unresolved(anyhow::anyhow!("another agent of this session answered"))
            }
            other => other,
        }
    }
}

/// A reload can check terminal records only before new tab runtimes
/// take their sockets. By the time it looks up its own chat, it has
/// already ruled out a terminal at that generation. A keyed retry must
/// never fence a terminal record as a chat start.
enum Lookup<'a> {
    Reload(Option<&'a super::host_handover::TerminalProbes>),
    Retry,
}

/// Follow session `session_id`'s launch record for launch `generation` to
/// the agent host it names, as a retried create does (R-FHJE0): the record,
/// then its first stage, then whatever serves the recorded socket.
///
/// With `Lookup::Retry`, a first stage that still runs is fenced as a retried
/// create fences it: waited for, then ended with the verified signal.
/// Without it, nothing is waited for or signalled, and a first stage that
/// still runs (or cannot be looked up) is unresolved: the reload passes
/// that, so a supervisor's start adds no process ending to what it already
/// does (R-7NVTN), and the keyed retry, which fences, can settle it later.
///
/// The shared step of every lookup of a launch whose address the row does
/// not have: a keyed create retry's evidence
/// ([`Supervisor::direct_launch_evidence`]), the recovery of an unconfirmed
/// launch by the reload and by that retry
/// ([`Supervisor::recover_unconfirmed_direct_launch`], R-1PMHJ, R-HQJ57), and
/// the reload's look past a restored row for a later launch
/// ([`later_direct_launch`]).
/// The tag must name `generation` itself. Before using the host for recovery
/// also check the row's agent with [`RecordedLaunchHost::for_agent`].
///
/// `held` names the sockets runtimes already drive. Such a socket is never
/// connected to, since a connection would take the host over from its
/// runtime (R-K6QFQ); it is unresolved here. The socket directory is
/// checked before the first stage is fenced and before any contact
/// ([`AgentLaunchRecord::socket_in`]), so a refused or unreadable directory
/// is unresolved too, never gone. The connection made to read the tag is
/// closed before this returns, which leaves the host as it was.
async fn find_recorded_launch_host(
    state_dir: &Path,
    boot_tag: Option<&str>,
    session_id: &str,
    generation: i64,
    faults: &super::FaultHooks,
    held: &std::collections::HashSet<HostName>,
    lookup: Lookup<'_>,
) -> RecordedLaunchHost {
    let artifacts = LaunchArtifacts::for_launch(state_dir, session_id, generation);
    let artifacts = match artifacts.resolve_host(boot_tag).await {
        Ok(found) => found,
        Err(error) => return RecordedLaunchHost::Unresolved(error.into()),
    };
    let path = artifacts.host();
    let record = if let Lookup::Reload(terminals) = lookup {
        match read_session_record(path).await {
            Ok(Some(SessionRecord::Agent(record))) => record,
            Ok(Some(SessionRecord::Terminal(record))) => {
                if let Some(terminals) = terminals
                    && terminals.gone(state_dir, &record).await
                {
                    return RecordedLaunchHost::Gone;
                }
                return RecordedLaunchHost::Unresolved(anyhow::anyhow!(
                    "a terminal agent's host may still run"
                ));
            }
            Ok(None) => return RecordedLaunchHost::NoRecord,
            Err(error) => return RecordedLaunchHost::Unresolved(error),
        }
    } else {
        // A retry can report this error to the caller. Keep its diagnostic
        // for every other header, even a damaged terminal record.
        match read_agent_launch_record(path).await {
            Ok(Some(record)) => record,
            Ok(None) if tokio::fs::try_exists(path).await.unwrap_or(true) => {
                return RecordedLaunchHost::Unresolved(anyhow::anyhow!(
                    "the launch record {} is not an agent launch record",
                    path.display()
                ));
            }
            Ok(None) => return RecordedLaunchHost::NoRecord,
            Err(error) => return RecordedLaunchHost::Unresolved(error),
        }
    };
    let end_starter = matches!(lookup, Lookup::Retry);
    let name = record.socket.clone();
    let (socket, info) =
        match look_up_agent_record(state_dir, path, &record, faults, held, end_starter).await {
            AtAgentRecord::Gone { .. } => return RecordedLaunchHost::Gone,
            AtAgentRecord::Unresolved(error) | AtAgentRecord::NoAnswer { error, .. } => {
                return RecordedLaunchHost::Unresolved(error);
            }
            // Only the tag is wanted; the connection goes before anything
            // adopts the host, so the two never overlap.
            AtAgentRecord::Answered {
                socket,
                connection,
                info,
            } => {
                drop(connection);
                (socket, info)
            }
        };
    match HostTag::decode(&info.tag) {
        Ok(tag)
            if tag.session_id == session_id
                && matches!(tag.role, HostRole::Agent { generation: found, .. } if found == generation) =>
        {
            if let Some(verified) = faults.agent_record_verified() {
                verified();
            }
            RecordedLaunchHost::Matched(RecordedHost { name, socket }, tag.role)
        }
        tag => {
            warn!(record = %path.display(), socket = %socket.display(), ?tag, "unexpected agent tag");
            RecordedLaunchHost::Unresolved(anyhow::Error::msg(recorded_agent_mismatch(
                &tag, session_id,
            )))
        }
    }
}

/// Explain a failed launch match without exposing another session's identity.
/// No build wrote version zero of the tag. Only a higher version calls
/// for an update before retrying, as in the runtime's tag refusal.
fn recorded_agent_mismatch(
    tag: &Result<HostTag, crate::hosts::UnreadableTag>,
    session_id: &str,
) -> &'static str {
    use crate::hosts::UnreadableTag;
    use crate::hosts::tag::TAG_VERSION;

    match tag {
        Ok(tag) if tag.session_id == session_id => {
            "another process from this session answered instead"
        }
        Ok(_) => "the agent process belongs to another session",
        Err(UnreadableTag::UnknownVersion(version)) if *version > TAG_VERSION => {
            "a newer version of Farhelm started it, so update Farhelm on this host first"
        }
        Err(_) => "Farhelm could not identify the agent process",
    }
}

/// A failed Restart can keep following a host whose child it couldn't
/// pin. A failed create has no previous run, and leaving that host up can
/// prevent Delete from ever finishing (R-KQHJK, R-1P2ZG).
enum UnreadChild {
    LeaveUnreadHost,
    EndUnreadHost,
}

/// Why [`Supervisor`]'s `session_agent_host` handed back no connection to
/// end a host over. Only silence can allow a verified signal.
#[derive(Debug, thiserror::Error)]
enum NotReached {
    /// A verified signal can still reach a silent host
    /// ([`Supervisor::end_agent_host_adopted`]).
    #[error("{why}")]
    NoAnswer {
        why: String,
        /// The process the client found serving the socket (peer
        /// credentials, or the process naming it), when it could tell.
        peer: Option<HostProcess>,
    },
    /// The directory check can fail transiently before any connection.
    #[error("the agent process was left alone: {0}")]
    Folder(crate::hosts::HostsDirError),
    /// Ownership failed. Nothing may be touched (R-EEMBV, R-HADPJ).
    #[error("{0}")]
    Refused(String),
}

/// A failed create may have no conversation to restart, so suggest
/// Delete instead. Both actions recheck the folder and ownership.
fn rollback_advice(error: &anyhow::Error, restart: bool) -> String {
    let folder = match error.downcast_ref::<NotReached>() {
        Some(NotReached::Refused(why)) => {
            return format!("Farhelm left that process alone because {why}.");
        }
        Some(NotReached::Folder(folder)) => Some(folder),
        _ => error.downcast_ref::<crate::hosts::HostsDirError>(),
    };
    if let Some(fix) = folder.and_then(|f| f.unsafe_folder()) {
        return if restart {
            format!("{fix} After fixing the folder, try restarting the session.")
        } else {
            fix
        };
    }
    if let Some(crate::hosts::HostsDirError::Io { path, source, .. }) = folder {
        let cause = format!(
            "Farhelm couldn't check the folder {} ({source}).",
            path.display()
        );
        return if restart {
            format!("{cause} Try restarting the session.")
        } else {
            format!(
                "{cause} {DELETE_LOSS} Once Farhelm can check the folder, try deleting the session."
            )
        };
    }
    if restart {
        format!(
            "Details: {error:#}. Try restarting the session. {DELETE_LOSS} To end the agent, try deleting the session."
        )
    } else {
        format!(
            "Details: {error:#}. {DELETE_LOSS} To end the agent and its processes, try deleting the session."
        )
    }
}

/// What the socket an agent launch record names holds, as
/// [`look_up_agent_record`] found it. Unlike [`RecordedLaunchHost`] this
/// judges no tag: each caller decides what tag it accepts.
#[derive(Debug)]
pub(crate) enum AtAgentRecord {
    /// The first stage is gone and nothing serves the socket (the client's
    /// verdict, which waits out any process still naming it, R-02JKD). A
    /// socket file a killed host left may remain.
    Gone { socket: PathBuf },
    /// A host answered with its `Info`, over `connection`, which owns the
    /// host until it is dropped (R-6JZWR). The caller checks the tag.
    Answered {
        socket: PathBuf,
        connection: Box<AgentConnection>,
        info: agent_host::protocol::Info,
    },
    /// Something serves the socket but did not answer usefully (stopped,
    /// wedged, busy, another protocol): `peer` is the process the client
    /// found serving it (peer credentials, or the process naming the
    /// socket), when it could tell. Never absence. Only an unconditional
    /// Delete acts on it, with the verified signal (R-JTD92); every other
    /// reader treats it as unresolved.
    NoAnswer {
        socket: PathBuf,
        peer: Option<HostProcess>,
        error: anyhow::Error,
    },
    /// Anything else that cannot be settled: a socket a runtime holds, a
    /// socket directory the check refuses or cannot read (R-9K9QQ), or a
    /// first stage that cannot be confirmed ended. Never absence.
    Unresolved(anyhow::Error),
}

/// Follow agent launch `record` (read from `path`, named in errors) to
/// whatever serves its socket: the checked lookup every reader that
/// contacts a recorded agent host shares, so the order R-RDTSP and R-9K9QQ
/// ask for is written once. In order: a socket in `held` (a runtime drives
/// it, R-K6QFQ) is unresolved without contact; the socket directory's check
/// ([`AgentLaunchRecord::socket_in`]); the first stage, fenced with
/// `end_starter` (waited for, then ended with the verified signal) or
/// otherwise only required to be gone; and then one connection.
///
/// The connection, when a host answers, is handed back rather than closed:
/// a keyed retry's lookup ([`find_recorded_launch_host`]) drops it once it
/// has read the tag, and Delete keeps it until it shuts the host down, so
/// it never acts on a replacement bound at the same socket in between
/// (R-FYA95, R-BYFGV).
pub(crate) async fn look_up_agent_record(
    state_dir: &Path,
    path: &Path,
    record: &AgentLaunchRecord,
    faults: &super::FaultHooks,
    held: &std::collections::HashSet<HostName>,
    end_starter: bool,
) -> AtAgentRecord {
    if held.contains(&record.socket) {
        warn!(record = %path.display(), "recorded agent host already held");
        return AtAgentRecord::Unresolved(anyhow::anyhow!(
            "a session is already using the recorded agent process"
        ));
    }
    let socket = if end_starter {
        match fence_agent_record_start(state_dir, path, record, faults).await {
            Ok(socket) => socket,
            Err(error) => return AtAgentRecord::Unresolved(error),
        }
    } else {
        let socket = match record.socket_in(state_dir) {
            Ok(socket) => socket,
            Err(error) => return AtAgentRecord::Unresolved(error),
        };
        let ended = match record.starter.is_running() {
            Ok(false) => Ok(()),
            Ok(true) => Err("it is still running".to_string()),
            Err(error) => Err(error),
        };
        if let Err(why) = ended {
            return AtAgentRecord::Unresolved(starter_unconfirmed(path, record, &why));
        }
        socket
    };
    match AgentConnection::connect_with(&socket, ClientDeadlines::default()).await {
        Err(ConnectError::Gone(_)) => AtAgentRecord::Gone { socket },
        Err(error @ (ConnectError::Busy { peer } | ConnectError::Unavailable { peer, .. })) => {
            warn!(record = %path.display(), socket = %socket.display(), error = %agent_connect_problem(&error), "agent host unavailable");
            AtAgentRecord::NoAnswer {
                socket,
                peer,
                error: anyhow::Error::msg(connect_cause(&error))
                    .context("the recorded agent process cannot be read"),
            }
        }
        Ok((connection, info)) => AtAgentRecord::Answered {
            socket,
            connection: Box::new(connection),
            info,
        },
    }
}

/// Fence agent launch `record`'s first stage (read from `path`) as a
/// retried create fences one, once the socket directory has passed its
/// check ([`AgentLaunchRecord::socket_in`]): waited for, then ended with
/// the verified signal, so it can bind nothing after the caller looked.
/// Returns the recorded socket's checked path; `Err` when the directory is
/// refused or unreadable (never absence, R-9K9QQ) or the first stage may
/// still run.
pub(crate) async fn fence_agent_record_start(
    state_dir: &Path,
    path: &Path,
    record: &AgentLaunchRecord,
    faults: &super::FaultHooks,
) -> anyhow::Result<PathBuf> {
    let socket = record.socket_in(state_dir)?;
    super::host_launch::fence_starter(record.starter, &socket, faults)
        .await
        .map_err(|why| starter_unconfirmed(path, record, &why))?;
    Ok(socket)
}

/// The process we knew about may already have exited while something
/// else still answers at the socket. Asking the user to check that PID
/// could point them at an unrelated process.
fn unconfirmed_agent_shutdown(pid: u32) -> String {
    format!("Farhelm last saw process {pid} and could not confirm shutdown")
}

/// Name the starter the user may need to check. The signal diagnostic
/// can include the private socket path, so keep it in the log.
fn starter_unconfirmed(path: &Path, record: &AgentLaunchRecord, why: &str) -> anyhow::Error {
    warn!(record = %path.display(), pid = record.starter.pid, %why, "unconfirmed agent start");
    anyhow::anyhow!(
        "Farhelm could not confirm that the process starting the agent (process {}) ended",
        record.starter.pid
    )
}

/// The reload's recovery of `row`'s launch when it awaits confirmation
/// ([`awaits_confirmation`]): the host its launch record names when that
/// host names this agent and this exact launch, for the reload to confirm and
/// adopt (R-1PMHJ, R-HQJ57), else `None`, which leaves the row as it is.
///
/// Only the row's own generation is looked at. A later host was already verified by
/// [`bring_up_to_date`] and must not be probed twice. A missing record, a gone host
/// or anything unresolved recovers nothing, and no other generation's host stands
/// in: after a Restart that claimed its generation and crashed before recording a
/// host, the earlier run's host is the run Restart was replacing, and taking it as
/// this launch would describe the wrong run. Those hosts stay for the session's
/// next Restart or Delete (R-BQ832, R-BYFGV). The next start, or a keyed create
/// retry, looks again.
///
/// Runs before the supervisor exists; the caller must own the state
/// directory, since reading the tag connects, which would take the host
/// over from a supervisor that does.
pub(super) async fn reloaded_launch_host(
    state_dir: &Path,
    later: &LaterLaunches<'_>,
    row: &crate::store::StoredSession,
) -> Option<RecordedHost> {
    match find_recorded_launch_host(
        state_dir,
        later.boot_tag,
        &row.id,
        row.generation,
        later.faults,
        later.held_agents,
        Lookup::Reload(None),
    )
    .await
    .for_agent(row.agent_instance.as_deref())
    {
        RecordedLaunchHost::Matched(host, _) => {
            info!(session = %row.id, generation = row.generation, socket = %host.socket.display(),
                "found an unconfirmed direct agent launch's host by its launch record");
            Some(host)
        }
        RecordedLaunchHost::NoRecord => {
            info!(session = %row.id, generation = row.generation,
                "an unconfirmed direct agent launch has no launch record; nothing to adopt");
            None
        }
        RecordedLaunchHost::Gone => {
            info!(session = %row.id, generation = row.generation,
                "an unconfirmed direct agent launch's host is gone; nothing to adopt");
            None
        }
        RecordedLaunchHost::Unresolved(error) => {
            warn!(session = %row.id, generation = row.generation, error = %format!("{error:#}"),
                "could not tell whether an unconfirmed direct agent launch's host runs; leaving \
                 it unadopted until the next start or a retried create");
            None
        }
    }
}

/// Look past `row`, a direct agent's, for a later launch of its session
/// (`host_handover`'s "Launches later than the row's"), by the launch records
/// alone: agent hosts are never scanned for (R-1PMHJ). The host of each is
/// asked for its tag and left as it was; no first stage is signalled.
async fn later_direct_launch(
    state_dir: &Path,
    later: &LaterLaunches<'_>,
    row: &crate::store::StoredSession,
) -> LaterLaunch<(i64, RecordedHost), anyhow::Error> {
    let Some(recorded) = later.recorded.of(&row.id) else {
        return LaterLaunch::Unreadable(anyhow::anyhow!("the launch records could not be listed"));
    };
    for &generation in recorded.iter().take_while(|g| **g > row.generation) {
        match find_recorded_launch_host(
            state_dir,
            later.boot_tag,
            &row.id,
            generation,
            later.faults,
            later.held_agents,
            Lookup::Reload(Some(&later.terminals)),
        )
        .await
        .for_agent(row.agent_instance.as_deref())
        {
            RecordedLaunchHost::NoRecord | RecordedLaunchHost::Gone => {}
            RecordedLaunchHost::Matched(host, _) => return LaterLaunch::Found((generation, host)),
            RecordedLaunchHost::Unresolved(error) => return LaterLaunch::Unreadable(error),
        }
    }
    LaterLaunch::None
}

/// The tag check already identified the socket the runtime should adopt. A second
/// probe could fail after the row moved, stranding the session without a runtime to
/// retry the connection.
pub(super) enum LaterDirect {
    FolderUnreadable,
    Unchanged,
    /// A failed change of agent left a terminal record at the row's own
    /// generation. Its starter and host are gone. There's no chat to find.
    GoneTerminal,
    Adopted(RecordedHost),
    Unreadable,
}

/// With no launch index, only a live child at the recorded address can
/// vouch for this run. Leave its connection to the normal reload runtime.
async fn live_at_address(
    state_dir: &Path,
    held: &std::collections::HashSet<HostName>,
    row: &crate::store::StoredSession,
) -> bool {
    let Some(name) = HostName::parse(&row.terminal_address) else {
        return false;
    };
    if held.contains(&name) || matches!(row.outcome, LastOutcome::Error { .. }) {
        return false;
    }
    let Ok(socket) = checked_agent_socket(state_dir, &name) else {
        return false;
    };
    let Ok((_connection, info)) =
        AgentConnection::connect_with(&socket, ClientDeadlines::default()).await
    else {
        return false;
    };
    let wanted = HostTag {
        session_id: row.id.clone(),
        created_ns: 0,
        role: HostRole::Agent {
            generation: row.generation,
            agent_instance: row.agent_instance.clone(),
        },
    };
    info.child_exit.is_none()
        && crate::direct_agent::runtime::adoption_refusal(&info, &wanted).is_none()
}

/// Move the row only on proof of a later launch. An unresolved later launch rules
/// out attaching to the older host recorded in the backup.
pub(super) async fn bring_up_to_date(
    state_dir: &Path,
    later: &LaterLaunches<'_>,
    row: &mut crate::store::StoredSession,
) -> LaterDirect {
    if later.recorded.of(&row.id).is_none() {
        if live_at_address(state_dir, later.held_agents, row).await {
            return LaterDirect::Unchanged;
        }
        stand_for_later_launch(row);
        return LaterDirect::FolderUnreadable;
    }
    let why = match later_direct_launch(state_dir, later, row).await {
        LaterLaunch::None => {
            // A failed change can leave the previous agent's Error (even
            // one with proof that the chat never started) beside a terminal
            // record. Check before the caller trusts that proof or hands
            // any more terminal sockets over to tab runtimes.
            if row.terminal_address.is_empty()
                && later
                    .recorded
                    .of(&row.id)
                    .is_some_and(|records| records.contains(&row.generation))
                && let Ok(artifacts) =
                    LaunchArtifacts::for_launch(state_dir, &row.id, row.generation)
                        .resolve_host(later.boot_tag)
                        .await
                && let Ok(Some(SessionRecord::Terminal(record))) =
                    read_session_record(artifacts.host()).await
            {
                if later.terminals.gone(state_dir, &record).await {
                    return LaterDirect::GoneTerminal;
                }
                stand_for_later_launch(row);
                return LaterDirect::Unreadable;
            }
            return LaterDirect::Unchanged;
        }
        LaterLaunch::Found((generation, host)) => {
            if later.move_row(row, generation).await {
                return LaterDirect::Adopted(host);
            }
            anyhow::anyhow!("it runs launch {generation}, which could not be recorded")
        }
        LaterLaunch::Unreadable(error) => error,
    };
    warn!(session = %row.id, generation = row.generation, error = %format!("{why:#}"),
        "the session was restarted after its record was written, and the later launch's agent \
         host cannot be used; leaving the session unknown and its record as it is");
    stand_for_later_launch(row);
    LaterDirect::Unreadable
}

/// Whether the launch record of `row`, a direct agent's Error with no address
/// and no stored proof that it left no host, shows that none is left: there
/// is no record, or nothing serves the socket it names (R-N0C8H).
///
/// Rows from before schema 44 need this. They cannot say whether their host
/// was gone, and a session whose failed run may still go on but cannot be
/// named refuses the app's Delete (R-JGQCF), so without this lookup a refused
/// create kept by an older build could not be deleted. A missing record
/// counts too, with the gap for older builds that R-CF6Z6 accepts, because
/// nothing is left to look up. A host that answers, and anything that cannot
/// be settled, is `false`: the row keeps saying that its agent may run.
///
/// Like [`reloaded_launch_host`] it signals nothing, and the caller must own
/// the state directory.
pub(super) async fn reloaded_error_has_no_host(
    state_dir: &Path,
    later: &LaterLaunches<'_>,
    row: &crate::store::StoredSession,
) -> bool {
    match find_recorded_launch_host(
        state_dir,
        later.boot_tag,
        &row.id,
        row.generation,
        later.faults,
        later.held_agents,
        Lookup::Reload(None),
    )
    .await
    {
        RecordedLaunchHost::NoRecord | RecordedLaunchHost::Gone => true,
        RecordedLaunchHost::Matched(host, _) => {
            warn!(session = %row.id, generation = row.generation, socket = %host.socket.display(),
                "a failed direct agent launch's host still runs; not treating its agent as ended");
            false
        }
        RecordedLaunchHost::Unresolved(error) => {
            warn!(session = %row.id, generation = row.generation, error = %format!("{error:#}"),
                "could not tell whether a failed direct agent launch left a host; not treating \
                 its agent as ended");
            false
        }
    }
}

/// The agent host name a socket path ends in, by which hosts are compared:
/// a runtime's socket is spelled from the absolute state directory, and two
/// spellings of one socket must never pass for two sockets.
pub(super) fn socket_name(socket: &Path) -> Option<HostName> {
    HostName::parse(socket.file_name()?.to_str()?)
}

/// The agent hosts the runtimes on `sessions` drive, by name: what a
/// supervisor's reload hands it for [`Supervisor::agent_hosts_driven_here`].
pub(super) fn driven_agent_hosts(
    sessions: &std::collections::HashMap<String, Arc<super::SessionEntry>>,
) -> std::collections::HashSet<HostName> {
    sessions
        .values()
        .filter_map(|entry| socket_name(entry.direct.as_ref()?.socket()))
        .collect()
}

/// Whether the launch record at `path` is a direct agent's, by its header,
/// for readers of terminal records that must leave it to this module. A
/// file that cannot be read is not judged one: the terminal reader's own
/// read reports it.
pub(crate) async fn is_agent_launch_record(path: &Path) -> bool {
    tokio::fs::read_to_string(path)
        .await
        .is_ok_and(|text| AgentLaunchRecord::is_agent_record(&text))
}

// ---- Which sessions are direct ---------------------------------------------------

/// Whether a session of `kind` runs as a directly integrated agent: the one
/// question every lifecycle branch here asks, answered by the kind's stream
/// (R-48XTJ: shared code never names a harness).
pub(crate) fn runs_direct(kind: AgentKind) -> bool {
    match kind.stream_kind() {
        StreamKind::DirectAgent => true,
        StreamKind::Grid => false,
    }
}

/// Check the current run under the lifecycle claim. A cached Error
/// can outlast the run, and two consecutive failures can look identical.
/// Checked against the raw failed run ([`farhelm_proto::SessionInfo::failed_run`]),
/// so a request drawn while the run might still have been running still
/// matches once exactly that run has ended. Stop already refuses an
/// unconfirmed launch.
pub(crate) fn check_failed_run(
    entry: &SessionEntry,
    expected: FailedRun,
) -> Result<(), &'static str> {
    let (_, failed_run) = crate::service::status::entry_info_and_failed_run(entry);
    expected.check(failed_run)
}

/// What the user asked for when [`stopped_direct_refusal`] refuses it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RefusedAction {
    Stop,
    Restart,
    Replace,
    /// A Delete that needs the agent ended, or any Delete of a host that no
    /// Delete ends.
    Delete,
}

/// A failed host shutdown can leave a chat's record behind even after
/// the sweep proved its agent stopped. Keep the proof for Replace.
enum ChatStopFailure {
    Sweep(anyhow::Error),
    AfterSweep(anyhow::Error),
}

/// The Restart wording exercised by the recovery-message tests.
#[cfg(test)]
pub(super) fn history_read_refusal(
    shown: &farhelm_proto::SessionInfo,
    unread: HostRunUnread,
) -> String {
    unread_chat_refusal(shown, unread, RefusedAction::Restart)
}

/// An unreadable chat may hide a running agent.
/// A failed connection can recover on retry. Only suggest the destructive
/// fallback after that, and leave an unidentified Error's Delete to
/// the app's separate warning (R-1P2ZG). The supervisor can't tell
/// whether deleting the session will take a whole environment with it.
fn unread_chat_refusal(
    shown: &farhelm_proto::SessionInfo,
    unread: HostRunUnread,
    action: RefusedAction,
) -> String {
    let unidentified = shown.failed_run_guard() == Some(FailedRun::Unknown);
    match unread {
        HostRunUnread::NotNow(why) => {
            let mut message = format!("{why}, so nothing was {}. Try again.", action.verb());
            if !unidentified {
                message.push_str(
                    " Delete removes the session and its Farhelm history. If the agent saved a \
                     copy, that copy stays on disk unless you also delete its sandbox or container. \
                     If retrying doesn't help, you can try deleting the session.",
                );
            }
            message
        }
        HostRunUnread::Unusable { stopped, .. } => {
            stopped_direct_refusal(unidentified, stopped, action)
        }
    }
}

impl RefusedAction {
    /// A record can refuse either relaunch before a host answers.
    fn relaunch(replace: Option<&ReplaceRequest>) -> Self {
        if replace.is_some() {
            Self::Replace
        } else {
            Self::Restart
        }
    }

    /// Say which request left the host alone.
    fn verb(self) -> &'static str {
        match self {
            Self::Stop => "stopped",
            Self::Restart => "restarted",
            Self::Replace => "replaced",
            Self::Delete => "deleted",
        }
    }
}

/// Ownership determines whether Delete can help. On Delete itself
/// only the caller knows which confirmation route applies.
fn stopped_direct_refusal(
    unidentified_run: bool,
    stopped: Stopped,
    action: RefusedAction,
) -> String {
    let verb = action.verb();
    let mut message = format!("{} Nothing was {verb}.", stopped.cause());
    if action == RefusedAction::Delete && stopped.delete_ends_host() {
        message.push_str(" The agent may still be running.");
        if stopped.newer_version() {
            message.push_str(" Update Farhelm on this host to use this session.");
        }
    } else if stopped.delete_ends_host() && unidentified_run {
        if stopped.newer_version() {
            message.push_str(" You can update Farhelm on this host.");
        }
        message.push_str(" If the session shows Error, Farhelm can't identify the failed run. ");
        message.push_str(crate::service::session_hosts::DELETE_RECOVERY);
    } else if let Some(advice) = stopped.advice() {
        message.push(' ');
        message.push_str(&advice);
    } else {
        message.push_str(
            " Farhelm left that process alone and can't stop, restart or delete this session.",
        );
    }
    message
}

/// Refuse Delete before teardown on known ownership failures (R-NNGTQ,
/// R-FYA95). Rechecking would displace the runtime (R-K6QFQ).
pub(crate) fn undeletable_direct_host(entry: &SessionEntry) -> Option<super::RequestError> {
    let status = entry.direct.as_ref()?.status();
    let stopped = status.stopped_for_good()?;
    (!stopped.delete_ends_host()).then(|| {
        super::RequestError::new(
            super::ErrorKind::Conflict,
            stopped_direct_refusal(status.run_id().is_none(), stopped, RefusedAction::Delete),
        )
    })
}

/// Delete accepts any launch or tab of this session. Addresses can
/// be reused. The refusal completes “the agent process …”.
pub(crate) fn agent_host_tag_refusal(tag: &[u8], session_id: &str) -> Option<String> {
    match HostTag::decode(tag) {
        Ok(tag) if tag.session_id == session_id => None,
        Ok(_) => Some("belongs to another session".to_string()),
        Err(error) => {
            warn!(problem = %agent_tag_problem(&error), "cannot verify agent ownership");
            Some(if Stopped::from(&error).newer_version() {
                "was started by a newer version of Farhelm, so update Farhelm on this host first"
                    .into()
            } else {
                "couldn't be identified as belonging to this session".into()
            })
        }
    }
}

/// Whether a direct Restart may stop a running agent, from the status of
/// the runtime it replaces and that runtime's socket (`None`: no runtime),
/// before anything stops:
/// `Ok(true)` when the agent runs and the Restart may stop it, `Ok(false)`
/// when no runtime reads it as running (it has exited, its host is gone, or
/// there is no runtime), or the refusal. `Ok(false)` only means the working
/// check that asks for consent does not apply; it does not mean nothing will
/// be stopped.
///
/// A runtime that cannot tell refuses, as Stop does, with or without the
/// user's consent to stop a working agent:
///
/// - Connecting or reconnecting: [`retrying_host_refusal`], which says
///   "try again shortly" unless the socket directory is what holds it
///   back. It may hold a stale core that still reads as running, and the
///   sweep would then reap a working agent without the user's consent.
/// - Stopped trying its host for good (R-BQ832): the cause's way out
///   ([`stopped_direct_refusal`]). The Restart sweeps nothing and leaves
///   the host untouched, which keeps R-HADPJ's promise for a host this
///   build cannot read: a newer Farhelm's agent may still be working.
///
/// No runtime at all means the agent's status is unknown to this
/// supervisor, so no consent is needed (`CONTRACT/sessions-restart.md`,
/// R-ZHVGQ: an unknown agent is stopped unasked). The Restart's settle may
/// still stop whatever an unheld host of the row's own launch runs
/// (R-RZ3CE, R-BQ832; [`Supervisor::settle_earlier_agent_hosts`]).
pub(super) fn direct_restart_may_stop(
    old: Option<(&DirectStatus, &Path)>,
) -> Result<bool, super::RequestError> {
    use super::{ErrorKind, RequestError};
    let Some((status, socket)) = old else {
        return Ok(false);
    };
    match status.agent_running() {
        Some(running) => Ok(running),
        None => match status.stopped_for_good() {
            Some(stopped) => Err(RequestError::new(
                ErrorKind::Conflict,
                stopped_direct_refusal(status.run_id().is_none(), stopped, RefusedAction::Restart),
            )),
            None => Err(RequestError::new(
                ErrorKind::Conflict,
                retrying_host_refusal(socket, "this session's", "nothing was restarted"),
            )),
        },
    }
}

/// Check liveness and stop consent from one sample. At decision time
/// use the status already read for conversation selection, before any
/// starts are fenced. At close use the reading that refused the close
/// to explain why (R-BB0YW). Return whether we saw a running agent,
/// even if it exits before the sweep.
fn check_chat_stop(
    old: Option<(&DirectStatus, &Path)>,
    stop_if_running: bool,
) -> Result<bool, super::RequestError> {
    let running = direct_restart_may_stop(old)?;
    if let Some((status, _)) = old {
        super::refuse_unconsented_stop_reading(
            running,
            stop_if_running,
            &status.session_status(),
            status.has_background_work(),
        )?;
    }
    Ok(running)
}

/// Where Restart learned of the conversation. A retry gives capture
/// time to catch up while the runtime's host still answers, even after
/// the agent itself has exited.
pub(super) enum RunSource {
    Live,
    Gone,
    EarlierLaunch,
}

/// A new session leaves the old history available even if the agent
/// doesn't accept a conversation ID from the user.
const START_NEW: &str = "Farhelm can't safely resume this conversation. Start a new session instead. This one keeps its history.";

/// Even without a transcript to carry, silently resuming the older
/// conversation would lose the switch (R-BPTZ2). Where supported, give the IDs in full
/// so the user can enter either in Restart with… (R-C34JG). An ID can
/// itself end in punctuation, so quote it wherever it appears.
fn mismatch_refusal(
    current: &str,
    saved: &str,
    harness: farhelm_proto::LaunchHarness,
    source: RunSource,
) -> super::RequestError {
    let recordable =
        crate::agent_kind::accepts_reported_conversation(harness.agent_kind(), current);
    let retry = recordable && matches!(source, RunSource::Live);
    let message = if !retry && !harness.offers_named_conversation() {
        "The last conversation Farhelm saw differs from the one saved for Restart. Nothing was restarted. Start a new session instead. This one keeps its history.".to_owned()
    } else if !recordable {
        format!(
            "This session's agent reported a conversation Farhelm cannot record, so it cannot \
             be resumed. Nothing was restarted. To resume the saved conversation in the app, use Restart \
             with… and enter “{saved}”."
        )
    } else {
        let offer_both = |reason: String| {
            format!(
                "{reason} Restart would resume the saved conversation (“{saved}”) instead, so \
                 nothing was restarted. In the app, use Restart with… and enter either conversation ID."
            )
        };
        match source {
            RunSource::Live => {
                "This session's agent moved to a conversation Farhelm hasn't recorded yet, so \
                 nothing was restarted. Try again shortly."
                    .to_owned()
            }
            RunSource::Gone => offer_both(format!(
                "The last conversation Farhelm saw was “{current}”, which isn't saved."
            )),
            RunSource::EarlierLaunch => offer_both(format!(
                "The previous launch was in a different conversation (“{current}”) that Farhelm hasn't saved."
            )),
        }
    };
    super::RequestError::new(super::ErrorKind::Conflict, message)
}

/// With no saved conversation, even the first offer check will refuse.
/// Give the user the same ID as the listing only if they can use it.
pub(super) fn unsaved_conversation_refusal(
    entry: &SessionEntry,
    reading: Option<&crate::direct_agent::runtime::DirectReading>,
    snapshot: &super::SessionSnapshot,
) -> Option<String> {
    let id = super::super::status::unsaved_conversation(
        entry,
        reading,
        snapshot.restart_offer,
        snapshot.captured_conversation.as_deref(),
    )?;
    if !entry
        .info
        .launch
        .agent_type()
        .is_some_and(|agent| agent.offers_named_conversation())
    {
        return Some(START_NEW.into());
    }
    Some(format!(
        "Farhelm has no saved conversation to resume for this session. The last conversation \
         Farhelm saw was “{id}”. To resume it in the app, use Restart with… and enter that ID."
    ))
}

/// The transcript a Restart carries from the run it replaces, or why it
/// is refused before anything stops (R-BQ832). Unless the user explicitly
/// named the target, the transcript has to belong to the saved conversation.
///
/// The carried transcript ends with the Restart separator between the
/// previous run's events and the new run's (R-TK73X), unless the run left
/// no transcript: a separator with nothing above it would divide nothing.
///
/// Warnings stay separate until we build the new checkpoint. They
/// belong below the separator, including when a clear makes us fall
/// back to a transcript chosen before the runtime closed. A failed
/// continuation can leave just the previous separator once its
/// warnings have been taken out (R-BQ832).
/// All of them are the new run's first events, not the old run's last,
/// because a `session/load` replay takes the carried transcript's place
/// (`CONTRACT.md`, R-ACCKR): the runtime issues the new run's warnings
/// again once the replay is done, and the old run's history it leaves to
/// the replay (`Core::apply`, "Rehydrate::Done").
pub(super) fn restart_carry(
    run: Option<CarriedRun>,
    named: bool,
    conversation: &str,
    harness: farhelm_proto::LaunchHarness,
    source: RunSource,
) -> Result<CarriedRun, super::RequestError> {
    let Some(run) = run else {
        return Ok(CarriedRun::default());
    };
    if !named && run.unconfirmed {
        return Err(super::RequestError::new(
            super::ErrorKind::Conflict,
            if harness.offers_named_conversation() {
                "Codex hasn't confirmed a message in this conversation. To start over, use Replace in the app."
            } else {
                START_NEW
            },
        ));
    }
    if !named
        && let Some(current) = &run.conversation
        && current != conversation
    {
        return Err(mismatch_refusal(current, conversation, harness, source));
    }
    Ok(separated(run))
}

/// Restart chooses its transcript twice if the agent is still live.
/// Only the chosen copy gets a separator, and only when there's
/// history above it that doesn't already end in one.
fn separated(mut run: CarriedRun) -> CarriedRun {
    let mut carried = tidy_carried(run.transcript);
    if carried
        .last()
        .is_some_and(|last| !is_restart_separator(last))
    {
        carried.push(DirectAgentOutput::Notice {
            kind: NoticeKind::Info,
            text: RESTART_SEPARATOR.to_string(),
        });
    }
    run.transcript = carried;
    run
}

/// The decision fixed the conversation. If a clear won the race with
/// the close, keep that conversation's transcript and what we knew
/// about a load in progress when we chose it. A prompt accepted
/// or taken back during the race must still have its fate at the close.
pub(super) fn carry_at_close(
    mut closed: CarriedRun,
    decided: CarriedRun,
    named: bool,
    conversation: &str,
) -> CarriedRun {
    if !named
        && (closed.unconfirmed
            || closed
                .conversation
                .as_deref()
                .is_some_and(|id| id != conversation))
    {
        closed.transcript = decided.transcript;
        closed.interrupted_load = decided.interrupted_load;
        closed.conversation = decided.conversation;
        closed.unconfirmed = decided.unconfirmed;
        closed
    } else {
        separated(closed)
    }
}

/// The reply to a Restart whose new agent did not start and whose undo the
/// database then refused: both reasons, and what to do (R-0GZCQ, R-BQ832).
///
/// One whole message rather than context added to `start`, because context
/// goes in front of what it wraps: the user would read the advice before the
/// failure it is about. The reply keeps the kind of `start`. The unsaved
/// undo does not change what the caller should make of the failed start.
pub(super) fn unsaved_undo_error(
    start: &anyhow::Error,
    undo: &anyhow::Error,
) -> super::RequestError {
    super::RequestError::new(
        super::error_kind(start),
        format!(
            "Farhelm couldn't start the agent again ({start:#}) and couldn't save that the \
             restart was undone ({undo:#}). Restart the session again once Farhelm can save on \
             this host."
        ),
    )
}

/// The run's transcript as the new run should show it above the Restart
/// separator (R-TK73X): a tool call the old run left open is closed as
/// cancelled, since that run will never finish it and the viewer would
/// otherwise draw it as running forever; and the old run's session
/// metadata and plan updates are dropped, since the new run announces its
/// own and the old ones draw nothing while still taking a share of the
/// transcript's bound (R-PS4ZX). Everything that draws a row, the old run's
/// exit included, is kept as it was.
///
/// The closing events go at the end, where the separator follows them, so
/// the earlier run's history stays in the order the agent produced it.
/// Restart never saw these calls end, so their cancellations carry no
/// finish time.
///
/// A carried transcript from before this tidying (an older supervisor's
/// Restart, or a frozen checkpoint golden, R-AE47K) still reaches viewers
/// untidied; the desktop app closes such open calls at the separator too.
fn tidy_carried(mut transcript: Vec<DirectAgentOutput>) -> Vec<DirectAgentOutput> {
    transcript.retain(|event| {
        !matches!(
            event,
            DirectAgentOutput::SessionMetaUpdated(_) | DirectAgentOutput::PlanUpdated { .. }
        )
    });
    let endings = open_call_endings(&transcript);
    transcript.extend(endings);
    transcript
}

/// Whether a direct Restart's last check, made as the old run stops taking
/// input (`DirectAgentHandle::close_if`, from `reading`), lets it close that
/// run and go on to stop the agent.
///
/// The rules are the decision-time ones, applied to the run as it stands at
/// the close (R-2AHS7, R-BB0YW): a runtime that cannot tell whether its
/// agent runs ([`DirectStatus::agent_running`]; [`direct_restart_may_stop`] words
/// the refusal; this covers a runtime still catching up with its host's
/// tail, which reads connecting, R-K32D7) and a working agent the request
/// has no consent to stop (`refuse_unconsented_stop`'s rule) keep the run.
/// Also called under a live runtime's lock, so it reads nothing beyond
/// `reading`; [`restart_close_refusal`] words the refusal afterwards.
pub(super) fn restart_may_close(reading: &ClosingReading, stop_if_running: bool) -> bool {
    match reading.status.agent_running() {
        None => false,
        Some(running) => !super::stop_needs_consent(
            running,
            stop_if_running,
            &reading.status.session_status(),
            reading.status.has_background_work(),
        ),
    }
}

/// Claude can accept Clear while Restart checks the launch or settles
/// hosts. Even with consent to stop, don't resume across that switch
/// (R-S249S). An unconfirmed root vetoes the close even if the published
/// status still names the selected conversation. A missing ID alone
/// doesn't contradict the selection.
pub(super) fn claude_can_resume_at_close(reading: &ClosingReading, conversation: &str) -> bool {
    !reading.unconfirmed
        && reading
            .status
            .core
            .as_ref()
            .and_then(|c| c.conversation.as_deref())
            .is_none_or(|id| id == conversation)
}

/// Explain a refused close from the reading that refused it, after
/// releasing the locks. Liveness and consent take precedence over the
/// caller's extra condition, just as they do at close (R-2AHS7).
pub(super) fn restart_close_refusal(
    reading: &ClosingReading,
    socket: &Path,
    stop_if_running: bool,
) -> super::RequestError {
    match check_chat_stop(Some((&reading.status, socket)), stop_if_running) {
        Err(refusal) => refusal,
        // Clear can invalidate the selected conversation while the
        // agent is still idle and the host is still connected.
        Ok(_) => super::RequestError::new(
            super::ErrorKind::Conflict,
            "this session's agent changed while it was being restarted, so nothing was \
             restarted; try again",
        ),
    }
}

/// The refusal of a Restart that would run the same launch again while
/// that launch's run is known to continue no conversation
/// (`status::continues_no_conversation`; `direct_agent` `CONTRACT.md`,
/// R-A6JEC): a plain Restart, or a Restart with the same launch, named or
/// not. Every one of those runs as a Restart (`DirectStart::restart`), so
/// its agent would fail it the way the run did, and R-3XDE5 says Restart is
/// then unavailable rather than tried.
///
/// It names the way back to the conversation, the `captured` one, which
/// the session keeps: a Restart with a launch whose agent can continue,
/// naming it. The ID is spelled out because the app's Restart with asks for
/// it while the session's offer is not `resume` (R-0B625); the failed
/// run's error names it too. With nothing captured only Replace is left.
pub(super) fn continues_none_refusal(captured: Option<&str>) -> String {
    let base = "This session cannot be restarted with its current launch. Its agent can neither \
                resume nor load a conversation.";
    match captured {
        Some(conversation) => format!(
            "{base} In the app, use Restart with… to enter conversation ID {} and choose a launch \
             that can continue it. To start over, use Replace in the app.",
            super::truncate_for_error(conversation)
        ),
        None => format!("{base} To start over, use Replace in the app."),
    }
}

/// What Stop answers when a direct agent's runtime, whose host's socket is
/// `socket`, cannot tell whether its agent runs: [`retrying_host_refusal`]
/// while the runtime is still connecting or retrying, and the cause's way
/// out once it has stopped retrying ([`stopped_direct_refusal`]), since
/// waiting would never help. Restart refuses the same states the same way
/// ([`direct_restart_may_stop`]).
pub(crate) fn unreadable_direct_stop_refusal(status: &DirectStatus, socket: &Path) -> String {
    match status.stopped_for_good() {
        Some(stopped) => {
            stopped_direct_refusal(status.run_id().is_none(), stopped, RefusedAction::Stop)
        }
        None => retrying_host_refusal(socket, "this session's", "nothing was stopped"),
    }
}

/// Why a Stop meant only for an ended agent refuses session `entry`, a
/// directly integrated agent's with no runtime, when nothing proves that its
/// agent ended: `None` when something does, and for every session this is
/// not about.
///
/// With no runtime there is nothing to ask, and that alone says nothing
/// about the process ([`crate::service::status::entry_evidence`]): a failed launch
/// can have left a host that nobody reads. An exit already recorded, or an
/// interruption, is evidence, and the session lists as ended because of it.
/// A recorded Error is not: it says that the launch failed, not that its
/// process went (R-JGQCF, R-CF6Z6).
///
/// From an Error row the app can ask again with consent to end any
/// run (R-1P2ZG). Name both ways to delete there, and Restart only
/// where it is offered.
pub(crate) fn unproven_end_stop_refusal(entry: &SessionEntry) -> Option<String> {
    let ended = matches!(
        *entry.run.outcome.lock().expect("outcome mutex poisoned"),
        LastOutcome::Exited { .. } | LastOutcome::Interrupted
    );
    if ended
        || entry.direct.is_some()
        || !runs_direct(entry.info.agent_kind)
        || crate::service::status::entry_evidence(entry)
            != crate::service::status::TerminalEvidence::Unattributed
    {
        return None;
    }
    let shown = crate::service::status::entry_info(entry);
    let restart = shown.restart_offer.can_restart();
    let shows_error = matches!(shown.status, SessionStatus::Error { .. });
    let mut message = String::from(
        "Farhelm can't tell whether this session's agent has ended. Nothing was stopped.",
    );
    if restart {
        message.push_str(" You can try restarting the session.");
    }
    message.push(' ');
    if shows_error {
        message.push_str(crate::service::session_hosts::DELETE_RECOVERY);
    } else {
        message.push_str(DELETE_LOSS);
        message.push_str(" To end any remaining processes, try deleting the session.");
    }
    Some(message)
}

/// What a Delete that needs the agent ended answers when the runtime cannot
/// tell whether it has, as [`unreadable_direct_stop_refusal`] answers Stop.
/// Return just the cause here. The caller adds recovery advice once it
/// knows which refusal takes precedence (R-JTD92).
/// A host no Delete ends never gets here: [`undeletable_direct_host`]
/// refuses it first.
pub(super) fn unreadable_direct_delete_refusal(
    status: &DirectStatus,
    socket: &Path,
) -> Result<String, super::RequestError> {
    match status.stopped_for_good() {
        Some(stopped) => Ok(stopped_direct_refusal(
            status.run_id().is_none(),
            stopped,
            RefusedAction::Delete,
        )),
        None => match crate::hosts::check_agent_socket(socket) {
            Ok(()) => Ok(
                "this session's agent process cannot be checked right now, so nothing was deleted"
                    .into(),
            ),
            Err(error) => Err(super::RequestError::new(
                super::ErrorKind::Conflict,
                retrying_host_refusal_for(Err(error), "this session's", "nothing was deleted"),
            )),
        },
    }
}

/// Whether a direct runtime cannot tell whether its agent runs but has not
/// given up on its host: still connecting, retrying, connected without a
/// restored core, or closed (`Link::Closed`, as between a failed teardown
/// closing it and its replacement starting). These are the states
/// [`retrying_host_refusal`] answers for Stop, Restart and a bulk
/// Replace's precheck. Delete has its own recovery unless the socket
/// folder itself blocks it ([`unreadable_direct_delete_refusal`]).
pub(crate) fn direct_runtime_retrying(status: &DirectStatus) -> bool {
    status.agent_running().is_none() && status.stopped_for_good().is_none()
}

/// The refusal of an action on a direct session whose runtime is retrying
/// ([`direct_runtime_retrying`]) its host at `socket`, so cannot tell
/// whether the agent runs, in the form "`whose` agent process … (or, when the
/// directory cannot be checked, "`whose` agent socket folder …"), so
/// `outcome`; what to do". `whose` names the session the way the action's
/// other messages do ("this session's", "The original session's" where the
/// refusal is a sentence of its own).
///
/// The socket directory is checked again here, live, rather than read off
/// the runtime's last reason: the user may have fixed or broken it since,
/// and the runtime only looks again on its next retry. Most retrying states
/// pass on their own, so "try again shortly". A directory the check refuses
/// (R-9K9QQ) holds the runtime back until the user makes it private, which
/// waiting never does, so the refusal names it and what is wrong with it
/// (R-0GZCQ). One that cannot be checked at all (an I/O error such as a
/// permission denied on the state directory) is not called unsafe: it is
/// reported as unreadable, with the error.
pub(super) fn retrying_host_refusal(socket: &Path, whose: &str, outcome: &str) -> String {
    retrying_host_refusal_for(crate::hosts::check_agent_socket(socket), whose, outcome)
}

/// [`retrying_host_refusal`] for the check's result `checked`, apart so
/// the wording of each result can be tested without building a directory
/// in each shape.
pub(super) fn retrying_host_refusal_for(
    checked: Result<(), crate::hosts::HostsDirError>,
    whose: &str,
    outcome: &str,
) -> String {
    use crate::hosts::HostsDirError;
    match checked {
        Ok(()) => {
            format!(
                "{whose} agent process cannot be checked right now, so {outcome}; try again shortly"
            )
        }
        Err(error @ HostsDirError::Io { .. }) => format!(
            "{whose} agent socket folder cannot be checked ({error}), so {outcome}; retry once \
             Farhelm can read it"
        ),
        Err(
            refused @ (HostsDirError::NotADirectory { .. }
            | HostsDirError::WrongOwner { .. }
            | HostsDirError::WrongMode { .. }
            | HostsDirError::NotInSocketDir { .. }),
        ) => format!(
            "{whose} agent process is not contacted while its socket folder is unsafe ({refused}), \
             so {outcome}; make that folder private again and retry"
        ),
    }
}

/// What a Restart's settling of a session's launch records found
/// ([`Supervisor::settle_earlier_agent_hosts`]).
#[derive(Default)]
pub(crate) struct EarlierLaunches {
    /// With permission to discard unreadable history there is still a host
    /// to end. Keep its identity and its pin through the sweep.
    discard_unreadable: Option<super::replace::Source>,
    /// Even a missing record can leave a scope. Only a lost agent's
    /// sweep needs to discover these launch numbers independently.
    unreadable_scopes: Option<Vec<String>>,
    /// Only the hosts that couldn't be settled the ordinary way. A
    /// silent spare doesn't tell us anything about the current chat's
    /// history. Keep the two sets separate through shutdown.
    spares: Option<Box<crate::service::session_hosts::ReplacementHosts>>,
    /// Every agent artifact reserves its number, even without a host record.
    highest: Option<i64>,
    /// A terminal launch can leave a profile even when undo restored
    /// the session's first chat, whose agent ID is still empty.
    retire_profiles: bool,
    /// The launches whose hosts were settled, with their files: the Restart
    /// sweeps their scopes, then removes their records.
    pub(crate) settled: Vec<(i64, LaunchArtifacts)>,
    /// The generation of the running launch's record, the host the
    /// replaced runtime reads, when one names it: the record the Restart
    /// removes once it has ended that host. Always `None` for a Restart
    /// with no runtime, which holds no host and so settles every record
    /// (`settled`), the row's own launch included.
    pub(crate) running: Option<i64>,
    /// The children of the settled launches' hosts that still run, each
    /// pinned over its host's kept connection (`hosts` or `terminals`): roots for the
    /// Restart's sweep, which a child that ignored its host's hangup is
    /// reaped from with what it started (R-KQHJK, R-SB991).
    pub(crate) roots: Vec<ProcessRoot>,
    /// The settled launches' chat hosts that still answered, each with the
    /// connection its tag was checked and its child pinned on, still
    /// running: the Restart sweeps first and only then shuts each down over
    /// that connection ([`Supervisor::end_earlier_agent_hosts`]), as Delete
    /// ends the hosts its preflight verified. No host is ended while any
    /// launch may still refuse, so a refused settle or sweep leaves every
    /// host and record as it was, for the next Restart or Delete to pin
    /// again; dropping these connections leaves the hosts running.
    pub(crate) hosts: Vec<EarlierHost>,
    /// Keep verified terminals through the same sweep. There is no chat
    /// transcript to read from them, even if the agent IDs happen to match.
    terminals: Vec<(i64, crate::service::session_hosts::RecordedHost)>,
    /// The settled host whose transcript this Restart carries, once
    /// [`Supervisor::read_newest_settled_host`] took it out of `hosts`. Its
    /// launch stays in `settled` and its child in `roots`, so its agent is
    /// swept with the others; the host and its record stay until the new
    /// host is published, because it holds the only copy of the transcript
    /// if this Restart fails too (R-BQ832).
    pub(crate) carried: Option<CarriedHost>,
}

/// A chat host tagged for exactly the launch Restart is settling.
/// Either kind of Restart can find one. Keep the connection its tag was
/// read on until shutdown or refusal.
///
/// Nothing else may connect to the host while this is held: an agent host
/// serves one client, and a newcomer takes it over (`take_over`), which
/// closes this connection and makes the shutdown over it fail, leaving the
/// host running and the Restart refused.
pub(crate) struct EarlierHost {
    /// Every settled host participates in cleanup. Only this agent's own
    /// launches can supply history or make Restart ask about work (R-BQ832).
    same_agent: bool,
    generation: i64,
    socket: PathBuf,
    connection: AgentConnection,
    /// The host's answer after its child was pinned, the newest on the
    /// connection: how far its output stands, and whether its agent exited,
    /// for a Restart that reads its run.
    info: agent_host::protocol::Info,
}

/// Only a chat Restart can recognize a launch of the current agent in
/// a chat host. A terminal Restart passes `None` even when both agents
/// lack an ID. Its held terminal says nothing about a chat's liveness.
pub(super) struct RestartingChat<'a> {
    instance: Option<&'a str>,
    has_runtime: bool,
}

/// [`EarlierLaunches::carried`]: what ending that host later needs, kept
/// from the connection it was read over, which is dropped once it is read.
pub(crate) struct CarriedHost {
    generation: i64,
    socket: PathBuf,
    /// The process the host was read from. Its tag was checked on that
    /// connection, so if the host no longer answers when its turn comes, the
    /// verified signal may go to this process (R-FYA95).
    process: Option<HostProcess>,
    /// A failed start can leave no runtime to consult on retry. Keep the
    /// only source of history or an interrupted load until its replacement
    /// has taken over, even if there is nothing to show the user yet.
    keep_until_publish: bool,
}

/// How long a Restart may take to read an earlier host's transcript
/// ([`Supervisor::read_newest_settled_host`]). The output a host keeps after
/// its last checkpoint is bounded and in memory (R-G7KCV), so a healthy one
/// is read in a fraction of this. The limit is for a host that hangs: the
/// user is waiting on the Restart, and nothing has stopped yet.
const SETTLED_HOST_READ_LIMIT: Duration = Duration::from_secs(10);

/// What a Restart's or the startup retry's check of one recorded launch
/// found at its socket ([`Supervisor::check_recorded_agent_host`]).
enum CheckedLaunchHost {
    /// Nothing serves it; the socket file was removed.
    Gone,
    /// A host tagged for exactly that launch of the session, with the
    /// connection its tag was read on, untouched otherwise (boxed: a
    /// connection is far larger than `Gone`).
    Ours {
        socket: PathBuf,
        connection: Box<AgentConnection>,
        /// Only Restart needs to distinguish agents of the same session.
        /// Keep the identity and exit evidence from the verified connection.
        role: HostRole,
        exited: bool,
    },
}

/// A recorded agent host that the settle refused to touch although its tag
/// reads as this session's ([`Supervisor::check_recorded_agent_host`]):
/// one tagged for another of the session's launches, or for one of its
/// tabs, answering at the recorded launch's socket.
///
/// It is carried as the root of the settle's error so that a refused
/// Restart can tell this case from every other: Delete ends such a host
/// ([`agent_host_tag_refusal`] accepts its tag) where the settle leaves it
/// alone, so only this refusal may name Delete as the way out. Every other
/// cause stops Delete the same way, so naming it would send the user to a
/// refusal: another session's or an unreadable tag, a host that does not
/// answer usefully, a start that cannot be fenced, a socket another
/// session's runtime holds, and this launch's own host whose end was not
/// confirmed, which Delete tries to end the same way and fails on alike.
#[derive(Debug)]
pub(crate) struct SessionHostUnsettled(pub(crate) String);

impl std::fmt::Display for SessionHostUnsettled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SessionHostUnsettled {}

/// Keep the connection error so Restart can explain it in terms
/// of the conversation it tried to read ([`conversation_connect_error`]).
#[derive(Debug)]
struct AgentUnreachable(ConnectError);

impl std::fmt::Display for AgentUnreachable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&connect_cause(&self.0))
    }
}

impl std::error::Error for AgentUnreachable {}

/// How an attempt to commit a direct agent's reported conversation ended
/// ([`Supervisor::record_direct_conversation`]), for the ticker's decision
/// whether the same value is worth another try.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Committed {
    /// Recorded, refused, or moot (the launch moved on): trying the same
    /// value again would end the same way.
    Settled,
    /// The store could not be read or written: the same value may succeed
    /// on a later tick.
    StoreFailed,
}

/// The parts of a direct agent's status a session list shows, compared by
/// the status watch to decide whether a change deserves a hint.
fn listed_status(status: &DirectStatus) -> impl PartialEq + use<> {
    let core = status.core.as_ref();
    (
        status.session_status(),
        // A permanent refusal overrides even a recorded outcome, and tells
        // the helm to drop what it cached, without changing the word: a
        // runtime still connecting already reads Unknown.
        status.refused_for_good(),
        // A durable launch error can gain its identity without a
        // change in the runtime's own status (still Unknown).
        status.run_id(),
        // Likewise its `agent_ended`, which the listing derives from this
        // answer while the durable Error stays (R-MQYER): an exit under a
        // recorded failure changes nothing above.
        status.agent_running(),
        status.host_missing(),
        // A witnessed exit can survive a reconnect with every other
        // field unchanged. While reconnecting, the listing withholds
        // the previous launch's conversation (R-MQYER).
        super::super::status::can_name_gone_conversation(status),
        (status.yolo_latched(), status.permission_summary()),
        status.restart_settling(),
        // A child can start or finish while the root stays Waiting.
        status.has_background_work(),
        status.background_work_unknown(),
        core.and_then(|core| core.conversation.clone()),
    )
}

/// A runtime for session `id`'s launch `generation`, driving the agent host
/// at `socket`, with no status watch: what a reload starts before the
/// supervisor exists (`serve` starts the watches once it does,
/// [`Supervisor::watch_direct_status`]). The host was left by an earlier
/// supervisor, so its adoption settles what a supervisor restart clears
/// (`RuntimeConfig::after_supervisor_start`).
pub(super) fn start_reloaded_runtime(
    id: &str,
    generation: i64,
    agent_instance: Option<&str>,
    kind: AgentKind,
    socket: &Path,
    capture: Option<crate::service::DirectCapture>,
    user_ended: bool,
) -> DirectAgentHandle {
    DirectAgentHandle::start(RuntimeConfig {
        known: KnownRun {
            user_ended,
            ..KnownRun::default()
        },
        capture,
        ..runtime_config(id, generation, agent_instance, kind, socket, true)
    })
}

/// The runtime configuration for session `id`'s agent host of launch
/// `generation` at `socket`; `after_supervisor_start` only for a starting
/// supervisor's first adoption of a host an earlier supervisor left: the
/// startup reload's runtimes ([`start_reloaded_runtime`]), and a keyed
/// create retry's recovery of an unconfirmed launch whose host no runtime of
/// this supervisor has driven ([`Supervisor::recover_unconfirmed_direct_launch`]).
///
/// The expected agent ID comes from the session, including on a reconnect.
/// A host cannot supply the identity under which it should be adopted.
fn runtime_config(
    id: &str,
    generation: i64,
    agent_instance: Option<&str>,
    kind: AgentKind,
    socket: &Path,
    after_supervisor_start: bool,
) -> RuntimeConfig {
    RuntimeConfig {
        capture: None,
        socket: socket.to_path_buf(),
        tag: HostTag {
            session_id: id.to_string(),
            // Not compared: the runtime checks the session and role.
            created_ns: 0,
            role: HostRole::Agent {
                generation,
                agent_instance: agent_instance.map(str::to_owned),
            },
        },
        kind,
        deadlines: ClientDeadlines::default(),
        after_supervisor_start,
        checkpoint_interval: crate::direct_agent::runtime::CHECKPOINT_INTERVAL,
        #[cfg(any(test, feature = "test-seams"))]
        wire_tap: None,
        #[cfg(any(test, feature = "test-seams"))]
        adoption_gate: None,
        known: KnownRun::default(),
    }
}

/// A bare exit code alone cannot tell us whether Stop caused the exit.
/// Both reload and a later Restart can see the annotation left by Stop.
pub(super) fn stopped_by_user(outcome: &LastOutcome) -> bool {
    matches!(
        outcome,
        LastOutcome::StopRequested
            | LastOutcome::Exited {
                annotation: Some(_),
                ..
            }
    )
}

// ---- Starting an agent host ------------------------------------------------------

/// A running direct agent's host as its session entry holds it.
#[derive(Clone)]
pub(crate) struct DirectHost {
    /// The runtime driving the host.
    pub(crate) handle: DirectAgentHandle,
    /// The socket's name, which the row records as its terminal address.
    pub(crate) name: HostName,
    /// The socket's full path.
    pub(crate) socket: PathBuf,
}

/// The host a create's launch started, which `launch_reserved` confirms and
/// publishes: a terminal host for a terminal agent, an agent host for a
/// direct one. Everything the create does after the start that depends on
/// which goes through here, so the create's rollback paths stay one.
pub(super) enum LaunchedHost {
    Terminal(crate::hosts::HostTerminal),
    Direct(DirectHost),
}

/// How long a failed create's rollback waits for a direct agent's runtime
/// that is still connecting to its host ([`LaunchedHost::child_to_sweep`]):
/// one connection attempt's own deadline. A runtime still connecting after it
/// counts as one that could not read its host.
const ROLLBACK_ADOPTION_WAIT: std::time::Duration = crate::hosts::client::CONNECT_DEADLINE;

impl LaunchedHost {
    /// What the row records as its terminal address: the socket's name.
    pub(super) fn recorded_address(&self) -> &str {
        match self {
            LaunchedHost::Terminal(terminal) => terminal.recorded_address(),
            LaunchedHost::Direct(direct) => direct.name.as_str(),
        }
    }

    /// How the host reads in an error about ending it.
    pub(super) fn description(&self) -> String {
        match self {
            LaunchedHost::Terminal(terminal) => {
                format!("the terminal host at {}", terminal.socket().display())
            }
            LaunchedHost::Direct(_) => "the agent process".to_string(),
        }
    }

    /// The host's child as this launch's runtime pinned it at adoption, not
    /// rechecked: what a session that a failed create keeps remembers
    /// (R-KQHJK). `None` when no adoption pinned one, or when the child had
    /// ended by then. A rollback about to sweep asks [`Self::child_to_sweep`].
    pub(super) fn pinned_child(&self) -> Option<ProcessRoot> {
        match self {
            LaunchedHost::Terminal(terminal) => terminal.status().pinned_child_identity(),
            LaunchedHost::Direct(direct) => direct.handle.pinned_child_identity(),
        }
    }

    /// The host's child, not rechecked, for a failed create's rollback to
    /// root its sweep at. `Ok(None)` when it had ended or its host is gone,
    /// and `Err`, saying why, when the runtime could not read it, so that the
    /// cleanup counts as unconfirmed (R-TMNM3).
    ///
    /// A terminal host is adopted, its child pinned, before a create goes on.
    /// A direct agent's runtime adopts its host in the background, so a
    /// create that fails at once can be here first, and this waits for it, up
    /// to [`ROLLBACK_ADOPTION_WAIT`]. Without the child, an agent that hides
    /// its marker, or what an agent started, would outlive the rollback
    /// unseen on a launch with no scope (R-KQHJK, R-SB991). The runtime must
    /// not have been closed yet. A connection of the rollback's own would not
    /// do instead: a host serves one client, so the two would take it from
    /// each other.
    pub(super) async fn child_to_sweep(&self) -> Result<Option<ProcessRoot>, String> {
        if let LaunchedHost::Direct(direct) = self {
            let mut watch = direct.handle.subscribe_status();
            // The outcome is read below, after the watch is let go: reading
            // the runtime's state while holding it can deadlock with the
            // runtime publishing its status.
            let _ = tokio::time::timeout(
                ROLLBACK_ADOPTION_WAIT,
                watch.wait_for(|status| !matches!(status.link, Link::Connecting)),
            )
            .await;
            // With no child pinned, an adopted host is one whose child had
            // ended. The host's own process is only one sign of an adoption:
            // the connection may not have been able to name it.
            let adopted = direct.handle.adopted_process().is_some();
            if self.pinned_child().is_none() && !adopted {
                let host = self.description();
                return match direct.handle.status().link {
                    Link::Connected | Link::Gone => Ok(None),
                    Link::Unavailable {
                        stopped: Some(stopped),
                        ..
                    } => Err(stopped.cause().into()),
                    Link::Unavailable { retry_refusal, .. } => Err(retry_refusal
                        .map(|problem| problem.message)
                        .unwrap_or_else(|| format!("{host} is unavailable"))),
                    Link::Connecting | Link::Closed { .. } => {
                        Err(format!("{host} did not answer in time"))
                    }
                };
            }
        }
        Ok(self.pinned_child())
    }

    /// The terminal a retained launching record publishes. A direct agent's
    /// runtime is closed instead (its host keeps running, and Delete finds
    /// it by its launch record), since a launching record is not a session
    /// anyone drives.
    pub(super) fn retained_terminal(&self) -> Option<crate::hosts::HostTerminal> {
        match self {
            LaunchedHost::Terminal(terminal) => Some(terminal.clone()),
            LaunchedHost::Direct(direct) => {
                direct.handle.close();
                None
            }
        }
    }
}

/// A direct agent started in a new agent host: what
/// [`Supervisor::spawn_direct_agent_in_host`] produced.
pub(super) struct SpawnedDirect {
    pub(super) host: DirectHost,
    /// The files this launch owns, as `SpawnedInHost::artifacts`.
    pub(super) artifacts: LaunchArtifacts,
    /// `host_scan` held shared since just before the first stage started,
    /// as `SpawnedInHost::spawning`.
    pub(super) spawning: tokio::sync::OwnedRwLockReadGuard<()>,
}

/// What a direct agent's protocol is told at its start, beyond the launch
/// command: the conversation to continue, the first prompt and the
/// instructions, plus the transcript a Restart carries.
pub(super) struct DirectStart {
    /// The paths checked under the authorized wrapper, for this launch
    /// only. A Restart needs a new check even for the same conversation.
    pub(super) installation: Option<crate::direct_agent::claude::probe::Installation>,
    /// Only a plain Restart can carry a saved pair. A missing choice
    /// within the pair leaves that setting to the agent.
    pub(super) config_overrides: Option<crate::store::DirectConfigOverrides>,
    pub(super) conversation: Option<String>,
    pub(super) initial_prompt: Option<String>,
    pub(super) synthetic_prompt: bool,
    pub(super) extra_instructions: Option<String>,
    pub(super) carried: CarriedRun,
    /// Restart continues the previous agent. A named Create or Replace
    /// also asks to continue a conversation, but any failure should be
    /// reported as a failed start (R-A6JEC).
    pub(super) restart: bool,
}

/// A supervisor started from another session can inherit its endpoint
/// token even when this host has no configured endpoint. Apply the
/// launch restriction to the entire child environment after injection.
pub(super) fn inject_direct_credentials(
    kind: AgentKind,
    credentials: RecipeCredentials,
    env: &mut Vec<(OsString, OsString)>,
) {
    credentials.inject(env);
    if kind.refuses_codex_endpoint() {
        env.retain(|(name, _)| name != CODEX_ENDPOINT_TOKEN_ENV);
    }
}

/// The initial checkpoint of one run of a direct agent, a create's or a
/// Restart's, as its new host is spawned with it
/// ([`crate::direct_agent::initial_checkpoint`]).
///
/// Every run mints its tool call stream IDs under a random tag of its own
/// ([`crate::direct_agent::fresh_run_tag`]). A Restart's new agent may
/// number its calls as the earlier run's did, and the earlier run's calls
/// stay on screen above the separator, so a tag shared with that run would
/// hand their IDs to new calls, and with them a fold the user set
/// (R-5B6V2). Every host spawn goes through here, so the service tests can
/// pin that each run's tag is fresh.
pub(super) fn run_initial_checkpoint(
    kind: AgentKind,
    installation: Option<crate::direct_agent::claude::probe::Installation>,
    plan: LaunchPlan,
    carried: impl Into<CarriedRun>,
) -> Option<Vec<u8>> {
    crate::direct_agent::initial_checkpoint(
        kind,
        installation,
        plan,
        carried,
        crate::direct_agent::fresh_run_tag(),
    )
}

/// Start with the saved selection for both readiness and the live driver.
/// Only the live driver gets the initial prompt and instructions. A Restart
/// can also replace the model and effort together.
fn direct_plan(cwd: String, selection: Option<&farhelm_proto::LaunchSelection>) -> LaunchPlan {
    LaunchPlan {
        cwd,
        conversation: None,
        model: selection.and_then(|s| s.model.clone()),
        effort: selection
            .and_then(|s| s.effort.as_ref())
            .map(|e| e.as_cli_arg().to_string()),
        exact_config_overrides: false,
        // The command needn't carry a flag even for YOLO.
        guarded: selection
            .is_none_or(|s| s.permissions != Some(farhelm_proto::LaunchPermission::Yolo)),
        guarded_reviewer: selection.and_then(|s| s.guarded_reviewer),
        synthetic_prompt: false,
        initial_prompt: None,
        system_prompt_append: None,
        restart: false,
    }
}

/// Only the helm can check current consent and trust (R-VMD4Q, R-83Q6H).
/// Even a plain Claude Restart must name the launch it checked. Otherwise
/// an unreadable cache entry could let Restart stop a running session
/// without checking either switch.
/// The caller compares any supplied launch under the same lifecycle claim.
pub(super) fn require_restart_source(
    entry: &SessionEntry,
    expected: Option<&farhelm_proto::SessionLaunch>,
) -> Result<(), super::RequestError> {
    if crate::direct_agent::needs_claude_adapter(entry.snapshot.kind) && expected.is_none() {
        return Err(super::RequestError::new(
            super::ErrorKind::Conflict,
            "Farhelm couldn't verify the saved Claude (Farhelm) launch. Refresh the session before restarting.",
        ));
    }
    Ok(())
}

impl Supervisor {
    /// The hello and the last check before launch must agree even when
    /// the helm was built for another platform.
    pub(in crate::service) const CLAUDE_DIRECT_SUPPORTED: bool = cfg!(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64"),
    ));

    /// A replay that already has an outcome never comes here. Keep the
    /// host path out of the stored launch so a retry that really starts
    /// a process has to resolve it again on the current installation.
    pub(super) async fn prepare_create_adapter(
        &self,
        request: &mut super::LaunchRequest,
    ) -> Result<Option<crate::direct_agent::claude::probe::Installation>, String> {
        if !crate::direct_agent::needs_claude_adapter(request.snapshot.kind) {
            return Ok(None);
        }
        // Even a retry with a recorded path must verify the allocation
        // before entering it. Check what we can without a folder first.
        if request.destination.is_fresh() {
            if !Self::CLAUDE_DIRECT_SUPPORTED {
                return Err(farhelm_proto::launch::CLAUDE_PLATFORM_REQUIRED.into());
            }
            Self::require_claude_trust(
                request
                    .launch
                    .agent_selection()
                    .and_then(|s| s.workspace_trust),
            )?;
            return Ok(None);
        }
        // Canonicalizing a second time could silently accept a symlink
        // that changed between approval and validation. Compare the supplied
        // spelling directly (R-FEC0R).
        if request.canonical_cwd.as_deref() != Some(request.cwd.as_str())
            || request.launch_cwd != request.cwd
        {
            return Err("Farhelm couldn't verify the approved Claude (Farhelm) folder.".into());
        }
        self.prepare_new_claude(&request.launch, &request.launch_cwd, &mut request.argv)
            .await
            .map(Some)
    }

    /// Only the allocation winner has a folder in which to run the wrapper.
    /// Keep the error on the session that owns it (R-T6ZVQ), including on
    /// recovery, before publishing anything the clone shim could consume.
    pub(super) async fn prepare_checkout_adapter(
        &self,
        destination: &super::DestinationResolution,
        row: &crate::store::StoredSession,
        argv: &mut Vec<String>,
        reserved: &super::Reserved,
    ) -> anyhow::Result<Option<crate::direct_agent::claude::probe::Installation>> {
        if !crate::direct_agent::needs_claude_adapter(row.launch.agent_kind()) {
            return Ok(None);
        }
        let result = if row.cwd == destination.planned_cwd() {
            self.prepare_new_claude(&row.launch, &row.cwd, argv).await
        } else {
            Err("The allocated checkout folder differs from the preview.".into())
        };
        match result {
            Ok(installation) => Ok(Some(installation)),
            Err(reason) => {
                let error = super::RequestError::new(
                    super::ErrorKind::Conflict,
                    format!(
                        "{reason} Farhelm kept the session and checkout folder for inspection. Use Delete to remove them."
                    ),
                );
                Err(self
                    .retain_create_refusal(reserved, error.into(), row)
                    .await)
            }
        }
    }

    /// Create and Replace start fresh. Only Restart may supply a Claude
    /// conversation. Bind the checked adapter to this launch alone.
    pub(super) async fn prepare_new_claude(
        &self,
        launch: &farhelm_proto::SessionLaunch,
        cwd: &str,
        command: &mut Vec<String>,
    ) -> Result<crate::direct_agent::claude::probe::Installation, String> {
        let selection = launch
            .agent_selection()
            .ok_or("Missing Claude (Farhelm) launch settings.")?;
        let plan = direct_plan(cwd.to_owned(), Some(selection));
        // Leave room in the host reply window for probe cleanup and spawn.
        let deadline = tokio::time::Instant::now() + Duration::from_secs(8);
        let (argv, installation) = self
            .prepare_claude(
                &plan,
                selection.workspace_trust,
                selection.wrapper_prefix.as_deref(),
                std::mem::take(command),
                deadline,
            )
            .await?;
        *command = argv;
        Ok(installation)
    }

    /// A missing decision can come from an older saved launch.
    fn require_claude_trust(trusted: Option<bool>) -> Result<(), &'static str> {
        match trusted {
            Some(true) => Ok(()),
            Some(false) => {
                Err("Claude (Farhelm) requires folder trust in Settings → Agents → Claude Code.")
            }
            None => Err("Farhelm couldn't verify folder trust for Claude (Farhelm)."),
        }
    }

    /// Check the approved path itself before entering it for shell startup.
    /// The caller must supply this start's trust decision. A terminal Claude
    /// trust entry has no bearing here.
    ///
    /// Any folder will do, home included. Terminal Claude's automatic trust
    /// skips home because it writes an entry that Claude extends to every
    /// folder below (R-40REP). A start here writes none.
    async fn check_claude_folder(cwd: &str, trusted: Option<bool>) -> Result<(), &'static str> {
        const FOLDER: &str = "Farhelm couldn't verify the approved Claude (Farhelm) folder.";
        Self::require_claude_trust(trusted)?;
        let folder = tokio::fs::canonicalize(cwd).await.map_err(|_| FOLDER)?;
        if folder.to_str() != Some(cwd)
            || !tokio::fs::metadata(&folder)
                .await
                .map_err(|_| FOLDER)?
                .is_dir()
        {
            return Err(FOLDER);
        }
        Ok(())
    }

    /// Resolve the host-owned slot once, after authorization and folder
    /// trust. The caller passes the pinned directory in the plan and the
    /// wrapper from the authorized selection. Never infer the boundary
    /// from a word in the command, even if it looks like our marker.
    ///
    /// Keep the literal argv for prepare_launch. Only the probe needs
    /// the executable projection here. Both use the same quoting rules.
    /// A Restart creates a new host and gets the current adapter. Adoption
    /// skips this path because the host already owns a running adapter.
    pub(super) async fn prepare_claude(
        &self,
        plan: &LaunchPlan,
        trusted: Option<bool>,
        prefix: Option<&[String]>,
        mut argv: Vec<String>,
        deadline: tokio::time::Instant,
    ) -> Result<
        (
            Vec<String>,
            crate::direct_agent::claude::probe::Installation,
        ),
        String,
    > {
        use crate::pi_extension::{CLAUDE_ADAPTER_V4, materialize_asset};
        // The supervisor runs on the session host. The desktop's platform
        // says nothing about which SDK and CLI the adapter would load.
        if !Self::CLAUDE_DIRECT_SUPPORTED {
            return Err(farhelm_proto::launch::CLAUDE_PLATFORM_REQUIRED.into());
        }
        const COMMAND: &str =
            "The Claude (Farhelm) launch command doesn't match the selected settings.";
        const ASSET: &str = "Couldn't prepare Claude (Farhelm) on the session host.";
        if argv != farhelm_proto::launch::claude_adapter_command(prefix).map_err(|_| COMMAND)? {
            return Err(COMMAND.into());
        }
        tokio::time::timeout_at(deadline, Self::check_claude_folder(&plan.cwd, trusted))
            .await
            .map_err(|_| "Checking the Claude (Farhelm) folder timed out.")??;
        let path = materialize_asset(&self.state_dir, &CLAUDE_ADAPTER_V4)
            .await
            .map_err(|error| {
                warn!(error = %format!("{error:#}"), "could not prepare the Claude adapter");
                ASSET
            })?;
        let path = path
            .to_str()
            .filter(|s| path.is_absolute() && !s.chars().any(char::is_control))
            .ok_or(ASSET)?;
        *argv.last_mut().ok_or(COMMAND)? = path.to_owned();
        let wrapped;
        let command = if let Some(words) = prefix {
            wrapped = [
                "bash".into(),
                "-c".into(),
                super::wrapped_agent_shell_line(&argv, words.len()).map_err(|_| COMMAND)?,
            ];
            &wrapped[..]
        } else {
            &argv[..]
        };
        let installation = crate::direct_agent::claude::probe::inspect(
            self.probe_shell(&plan.cwd).await,
            plan,
            self.user_home.as_deref(),
            self.session_bin_dir(),
            command,
            deadline,
        )
        .await?;
        Ok((argv, installation))
    }

    /// Restart must reject an incompatible endpoint while the old agent is
    /// still running. Use the checked snapshot for the spawn too. A credential
    /// sync in between must not introduce a token we never checked.
    pub(super) async fn direct_credentials(
        &self,
        kind: AgentKind,
    ) -> anyhow::Result<RecipeCredentials> {
        let credentials =
            RecipeCredentials::read(&crate::recipe_credentials::host_file(&self.state_dir)).await?;
        kind.validate_codex_endpoint(credentials.codex_endpoint.is_some())
            .map_err(|reason| super::RequestError::new(super::ErrorKind::Conflict, reason))?;
        Ok(credentials)
    }

    /// Start one launch's direct agent in a new agent host, tagged with its
    /// session, launch generation and optional agent ID, and start its runtime.
    ///
    /// The launch is prepared exactly as a terminal agent's
    /// (`Self::prepare_launch`: the spec, the login shell, the hold step, the
    /// scope wrapper and the shim), and its window command then runs behind the
    /// protocol pre-step (`launch::protocol_stdio_command`), which keeps the
    /// agent's protocol pipes away from everything the launch runs before the
    /// agent (R-ZBF29, R-74159). Its child gets the terminal agent's
    /// environment; only the preparation's Git and its post-clone command get
    /// Git's terminal prompts off, since no terminal shows a prompt
    /// (`launch::git_preparation_command` and `launch::post_clone_command`,
    /// R-20EX4). The host starts with the runtime's initial checkpoint
    /// (`direct_agent::initial_checkpoint`), built from the launch's selection
    /// and `start`.
    ///
    /// The launch record is written before the first stage is given its
    /// spec, as `spawn_agent_in_host` writes a terminal host's, under the
    /// agent format's header. Failures map onto [`HostSpawnFailure`] the
    /// same way, so a create rolls back from either kind of host alike.
    #[allow(clippy::too_many_arguments)]
    #[allow(
        clippy::result_large_err,
        reason = "one launch per call, never a hot path; the failure hands the caller the \
                  launch's artifact owner by value, as spawn_agent_in_host's does"
    )]
    async fn spawn_direct_agent_in_host(
        &self,
        id: &str,
        session_token: &str,
        generation: i64,
        agent_instance: Option<&str>,
        argv: Vec<String>,
        shell_source: Option<ShellSource<'_>>,
        snapshot: &IntegrationSnapshot,
        args_mode: FarhelmArgsMode,
        cwd: &str,
        scope: Option<&str>,
        preparation: Option<crate::launch::CheckoutPreparation>,
        start: DirectStart,
        mut credentials: RecipeCredentials,
        fallback: Option<&crate::direct_agent::runtime::Recovery>,
    ) -> Result<SpawnedDirect, HostSpawnFailure> {
        let selection = match shell_source {
            Some(ShellSource::Agent(selection)) => Some(selection.clone()),
            Some(ShellSource::Command(_)) | None => None,
        };
        let PreparedLaunch {
            cwd,
            artifacts,
            shell,
            cmd,
            ..
        } = self
            .prepare_launch(
                id,
                session_token,
                generation,
                argv,
                shell_source,
                snapshot,
                args_mode,
                cwd,
                scope,
                preparation,
                // The first prompt is the protocol's first turn, never an
                // argument (R-A6JEC).
                None,
                false,
                snapshot.stage_endpoint(&mut credentials),
                // Instructions travel in the protocol too (`plan` below).
                None,
            )
            .await
            .map_err(HostSpawnFailure::Spec)?;
        // A saved pair replaces both launch selectors. Falling back one
        // field at a time would resurrect the launch's effort after a
        // switch to a model with no effort option.
        let mut plan = direct_plan(cwd.clone(), selection.as_ref());
        if let Some(saved) = start.config_overrides {
            plan.model = saved.model;
            plan.effort = saved.effort;
            plan.exact_config_overrides = true;
        }
        plan.conversation = start.conversation;
        plan.initial_prompt = start.initial_prompt;
        plan.synthetic_prompt = start.synthetic_prompt;
        plan.restart = start.restart;
        // A hooked agent would get this through `{farhelm_args}` (R-035YF).
        plan.system_prompt_append = self
            .seams
            .agent_instructions
            .announces()
            .then(|| crate::agent_kind::instructions_with(start.extra_instructions.as_deref()));
        let Some(initial_checkpoint) =
            run_initial_checkpoint(snapshot.kind, start.installation, plan, start.carried)
        else {
            return Err(HostSpawnFailure::Host {
                artifacts,
                left: HostLeft::Nothing,
                error: anyhow::anyhow!(
                    "cannot prepare the direct agent driver for {:?}",
                    snapshot.kind
                ),
            });
        };
        let _starting = match self.starting_launch() {
            Ok(starting) => starting,
            Err(LaunchesClosed) => {
                return Err(HostSpawnFailure::Host {
                    artifacts,
                    error: anyhow::anyhow!(
                        "Farhelm's supervisor is stopping, so no agent process was started"
                    ),
                    left: HostLeft::Nothing,
                });
            }
        };
        let shell_variable = self.host_shell_variable(&shell).await;
        let mut env = agent_host_child_env(
            std::env::vars_os(),
            self.seams.session_start_path.as_deref(),
            &self.seams.launch_env,
            &shell_variable,
            &cwd,
        );
        if let Err(error) =
            crate::github_token::inject(&mut env, &crate::github_token::host_file(&self.state_dir))
        {
            return Err(HostSpawnFailure::Host {
                artifacts,
                error,
                left: HostLeft::Nothing,
            });
        }
        inject_direct_credentials(snapshot.kind, credentials, &mut env);
        env.sort();
        let child = AgentChildSpec {
            argv: crate::launch::protocol_stdio_command(&self.farhelm_exe, cmd)
                .into_iter()
                .map(OsString::from)
                .collect(),
            cwd: PathBuf::from(&cwd),
            env,
            journal_cap: DEFAULT_AGENT_JOURNAL_CAP,
            initial_checkpoint: Some(initial_checkpoint),
        };
        let tag = HostTag {
            session_id: id.to_string(),
            created_ns: crate::hosts::tag::creation_stamp(),
            role: HostRole::Agent {
                generation,
                agent_instance: agent_instance.map(str::to_owned),
            },
        };
        let not_started = |artifacts, error: anyhow::Error| HostSpawnFailure::Host {
            artifacts,
            error: error.context("starting the session's agent process"),
            left: HostLeft::Nothing,
        };
        let name = match crate::hosts::free_agent_host_name(&self.state_dir) {
            Ok(name) => name,
            Err(error) => return Err(not_started(artifacts, error.into())),
        };
        let spawning = self.host_scan.clone().read_owned().await;
        let starting = match crate::hosts::start_agent_host(
            &self.host_program(),
            &self.state_dir,
            name,
            child,
            &tag,
        ) {
            Ok(starting) => starting,
            Err(error) => return Err(not_started(artifacts, error.into())),
        };
        let Some(starter) = starting.starter() else {
            return Err(not_started(
                artifacts,
                anyhow::anyhow!("its first stage's process could not be read"),
            ));
        };
        let record = AgentLaunchRecord {
            socket: starting.name().clone(),
            starter,
        };
        let artifacts = match crate::launch::publish_host_record(
            artifacts.host(),
            self.boot_tag(),
            record.encode().as_bytes(),
        )
        .await
        {
            Ok(path) => artifacts.with_host(path),
            Err(error) => {
                return Err(not_started(
                    artifacts,
                    anyhow::Error::new(error).context("recording the launch's agent process"),
                ));
            }
        };
        // A refusal gives the user the first stage's reason. Keep the
        // socket for the log before finish takes ownership of it.
        let socket = starting.socket().to_path_buf();
        let spawned = match starting.finish().await {
            Ok(spawned) => spawned,
            Err(error) => {
                // MayRemain's Display includes the socket that rollback needs.
                // The caller reports whether cleanup succeeded. Keep the start
                // failure there, and the socket in the log. Other errors carry
                // details the user may need, including the socket path limit.
                let (error, left) = match error {
                    SpawnError::MayRemain { socket, reason } => {
                        warn!(socket = %socket.display(), %reason, "agent start unconfirmed");
                        (anyhow::Error::msg(reason), HostLeft::MayRemain { socket })
                    }
                    SpawnError::Refused { status, .. } => {
                        warn!(socket = %socket.display(), status, "agent start refused");
                        (anyhow::Error::new(error), HostLeft::Nothing)
                    }
                    SpawnError::StateDir(_)
                    | SpawnError::HostsDir(_)
                    | SpawnError::Tag(_)
                    | SpawnError::Name(_)
                    | SpawnError::Start { .. }
                    | SpawnError::Abandoned { .. } => {
                        (anyhow::Error::new(error), HostLeft::Nothing)
                    }
                };
                return Err(HostSpawnFailure::Host {
                    artifacts,
                    error: error.context("starting the session's agent process"),
                    left,
                });
            }
        };
        // A host can disappear before its first checkpoint reaches
        // this runtime. Keep the undelivered list until adoption.
        let handle = match fallback {
            Some(prompts) => self.start_direct_runtime_as(
                id,
                generation,
                agent_instance,
                snapshot.kind,
                &spawned.socket,
                false,
                KnownRun {
                    recovery: prompts.clone(),
                    ..KnownRun::default()
                },
            ),
            None => self.start_direct_runtime(
                id,
                generation,
                agent_instance,
                snapshot.kind,
                &spawned.socket,
            ),
        };
        // In the versioned layout the window starts with the hold step, as a
        // terminal agent's does, and an orderly stop waits for it the same way.
        self.track_pending_direct_hold(
            id,
            generation,
            artifacts.spec(),
            handle.subscribe_status(),
            handle.stop_closed_flag(),
        );
        Ok(SpawnedDirect {
            host: DirectHost {
                handle,
                name: spawned.name,
                socket: spawned.socket,
            },
            artifacts,
            spawning,
        })
    }

    /// A create's start of its direct agent, brought to the shape
    /// `launch_reserved` rolls back from (`StartedLaunch`, `FailedStart`),
    /// as its terminal start is. A host that may remain after a failed start
    /// is this launch's own (its socket name was drawn for it), so it is
    /// ended here; one that cannot be confirmed ended keeps the row. Its
    /// child is read first and handed back for the caller's sweep, as a
    /// failed Restart's is. [`Self::end_agent_host_rooted`] tries to end
    /// this host even if it can't read its child (R-KQHJK). The
    /// outer `Err` is a simulated crash, returned with no cleanup.
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn start_direct_create(
        &self,
        id: &str,
        session_token: &str,
        generation: i64,
        agent_instance: Option<&str>,
        argv: Vec<String>,
        shell_source: Option<ShellSource<'_>>,
        snapshot: &IntegrationSnapshot,
        args_mode: FarhelmArgsMode,
        cwd: &str,
        scope: Option<&str>,
        preparation: Option<crate::launch::CheckoutPreparation>,
        start: DirectStart,
    ) -> anyhow::Result<Result<super::StartedLaunch, super::FailedStart>> {
        let credentials = match self.direct_credentials(snapshot.kind).await {
            Ok(credentials) => credentials,
            Err(error) => return Ok(Err(super::FailedStart::Spec(error))),
        };
        let spawned = self
            .spawn_direct_agent_in_host(
                id,
                session_token,
                generation,
                agent_instance,
                argv,
                shell_source,
                snapshot,
                args_mode,
                cwd,
                scope,
                preparation,
                start,
                credentials,
                None,
            )
            .await;
        match spawned {
            Ok(SpawnedDirect {
                host,
                artifacts,
                spawning,
            }) => Ok(Ok(super::StartedLaunch {
                terminal: LaunchedHost::Direct(host),
                artifacts,
                // A direct agent has no hooks: its identity and status
                // arrive over its protocol.
                hooked: false,
                tracking_skip: None,
                persistent_hook_setup: farhelm_proto::PersistentHookSetup::default(),
                spawning: Some(spawning),
            })),
            Err(HostSpawnFailure::Spec(error)) => Ok(Err(super::FailedStart::Spec(error))),
            #[cfg(any(test, feature = "test-seams"))]
            Err(HostSpawnFailure::Interrupted(error)) => Err(error),
            Err(HostSpawnFailure::Host {
                artifacts,
                error,
                left,
            }) => {
                let (left, child) = match left {
                    HostLeft::Nothing => (None, Ok(None)),
                    HostLeft::MayRemain { socket } => {
                        let EndedStart { ended, child } = self
                            .end_agent_host_rooted(&socket, id, UnreadChild::EndUnreadHost)
                            .await;
                        // Ending the host that answers does not settle a
                        // first stage that could not be reaped, and the
                        // caller records that no host is left (R-N0C8H).
                        let ended = match ended {
                            Ok(()) => {
                                self.fence_failed_direct_start(id, generation, &artifacts)
                                    .await
                            }
                            Err(why) => Err(why),
                        };
                        let left = ended.err().map(|why| {
                            warn!(session = %id, socket = %socket.display(), error = %format!("{why:#}"), "unconfirmed agent end");
                            let advice = rollback_advice(&why, false);
                            format!("An agent process may still be running, so Farhelm kept session {id}. {advice} Original error")
                        });
                        (left, child)
                    }
                };
                Ok(Err(super::FailedStart::Terminal {
                    artifacts,
                    error,
                    left,
                    child,
                }))
            }
        }
    }

    /// Start the runtime for the agent host at `socket`, which must carry
    /// session `id`'s tag for launch `generation`, and the status watch
    /// beside it (module docs, "The runtime and its watch"). The watch ends
    /// with the runtime.
    ///
    /// For a host this supervisor started or already ran (a create's, a
    /// Restart's, the previous host a refused Restart or a failed Delete
    /// reopens): the run goes on, so the runtime keeps the YOLO latch the
    /// checkpoint saved (R-P951M), unlike the startup reload's.
    pub(crate) fn start_direct_runtime(
        &self,
        id: &str,
        generation: i64,
        agent_instance: Option<&str>,
        kind: AgentKind,
        socket: &Path,
    ) -> DirectAgentHandle {
        self.start_direct_runtime_as(
            id,
            generation,
            agent_instance,
            kind,
            socket,
            false,
            KnownRun::default(),
        )
    }

    /// [`Self::start_direct_runtime`] with the YOLO latch's rule chosen by
    /// the caller: `after_supervisor_start` for this process's first
    /// adoption of a host an earlier supervisor left, which a retried
    /// create's recovery can be (R-P951M, R-3CZP5). Either way the host
    /// counts as driven here from now on
    /// ([`Supervisor::agent_hosts_driven_here`]), so a later adoption of it
    /// by this process is a reconnect. `known` is what is already known of
    /// the run on this host ([`KnownRun`] says which runtimes have any);
    /// a fresh runtime may have only the previous prompts for Restart.
    #[allow(clippy::too_many_arguments)]
    fn start_direct_runtime_as(
        &self,
        id: &str,
        generation: i64,
        agent_instance: Option<&str>,
        kind: AgentKind,
        socket: &Path,
        after_supervisor_start: bool,
        known: KnownRun,
    ) -> DirectAgentHandle {
        let handle = DirectAgentHandle::start(RuntimeConfig {
            capture: Some(crate::service::DirectCapture::new(
                id,
                generation,
                &self.store,
                &self.capture_locks,
                &self.may_record,
            )),
            #[cfg(any(test, feature = "test-seams"))]
            wire_tap: self.seams.direct_wire_tap.clone(),
            #[cfg(any(test, feature = "test-seams"))]
            adoption_gate: self.seams.faults.agent_adoption_gate().cloned(),
            known,
            ..runtime_config(
                id,
                generation,
                agent_instance,
                kind,
                socket,
                after_supervisor_start,
            )
        });
        if let Some(name) = socket_name(socket) {
            self.agent_hosts_driven_here
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .insert(name);
        }
        self.watch_direct_status(&handle);
        handle
    }

    /// Whether a runtime of this process has driven the agent host at
    /// `socket` ([`Supervisor::agent_hosts_driven_here`]).
    fn agent_host_driven_here(&self, socket: &Path) -> bool {
        socket_name(socket).is_some_and(|name| {
            self.agent_hosts_driven_here
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .contains(&name)
        })
    }

    /// Drop an ended agent host from [`Supervisor::agent_hosts_driven_here`]:
    /// nothing adopts it again, and the set stays the size of the hosts
    /// still running.
    fn forget_driven_agent_host(&self, socket: &Path) {
        if let Some(name) = socket_name(socket) {
            self.agent_hosts_driven_here
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .remove(&name);
        }
    }

    /// The status watch beside a direct agent's runtime (module docs, "The
    /// runtime and its watch"): one per runtime, ending when it closes.
    pub(crate) fn watch_direct_status(&self, handle: &DirectAgentHandle) {
        if let Some(capture) = handle.capture() {
            capture.watch(&self.change_hints);
        }
        let hints = Arc::clone(&self.change_hints);
        let mut watch = handle.subscribe_status();
        // Start comparing before the handle is published. A permanent
        // refusal can be the only change, even before this task runs.
        let mut listed = listed_status(&watch.borrow_and_update());
        tokio::spawn(async move {
            while watch.changed().await.is_ok() {
                let status = watch.borrow_and_update().clone();
                let now = listed_status(&status);
                if now != listed {
                    listed = now;
                    hints.mark();
                }
                // Both end the runtime's task: nothing changes after them.
                if matches!(status.link, Link::Closed { .. } | Link::Gone) {
                    return;
                }
            }
        });
    }

    /// The runtime a create or Restart may publish now, under
    /// `Self::sessions`, which the caller holds: `host` itself, unless an
    /// orderly stop has begun (`Self::hosts_stopping`), when nothing would
    /// close it before the process exits. It is closed then, which leaves
    /// its host running for the next supervisor, and nothing is published;
    /// the row and launch record already say where the host is.
    pub(crate) fn publishable_direct(&self, host: Option<DirectHost>) -> Option<DirectHost> {
        match host {
            Some(host) if self.hosts_stopping() => {
                host.handle.close_for_stop(None);
                info!(socket = %host.socket.display(),
                    "the supervisor is stopping; leaving a new agent host to the next one");
                None
            }
            other => other,
        }
    }

    /// End a host a create started and could not publish, for its rollback:
    /// a terminal host by `end_launch_host`, an agent host by closing its
    /// runtime and then [`Self::end_agent_host_adopted`]. `Ok` means it is
    /// confirmed gone.
    pub(super) async fn end_unpublished_launch(
        &self,
        launched: &LaunchedHost,
        session_id: &str,
    ) -> anyhow::Result<()> {
        match launched {
            LaunchedHost::Terminal(terminal) => self
                .end_launch_host(Some(terminal), terminal.socket(), session_id)
                .await
                .map_err(|why| anyhow::anyhow!(why)),
            LaunchedHost::Direct(direct) => {
                direct.handle.close();
                self.end_agent_host_adopted(
                    &direct.socket,
                    session_id,
                    direct.handle.adopted_process(),
                    false,
                )
                .await
                .map_err(|why| anyhow::anyhow!(why))
            }
        }
    }

    /// Whether session `session_id`'s first launch started a direct agent's
    /// host, for a retried create whose row does not show it launched: the
    /// agent-host counterpart of `host_launch_evidence`, with the same bias
    /// (relaunching needs positive evidence of absence).
    ///
    /// A published runtime is the launch. Otherwise the first launch's
    /// record decides ([`find_recorded_launch_host`], fencing its first
    /// stage): no record or nothing at its socket is absence, a host tagged
    /// for this session's first launch is the launch, and anything else
    /// leaves the answer unresolved. Finding the host only answers the
    /// question; adopting it is [`Self::recover_unconfirmed_direct_launch`].
    pub(super) async fn direct_launch_evidence(&self, session_id: &str) -> super::LaunchEvidence {
        let published = self.sessions.lock().await.get(session_id).cloned();
        if published.is_some_and(|entry| entry.direct.is_some()) {
            return super::LaunchEvidence::Present;
        }
        let held = self.held_agent_sockets().await;
        match find_recorded_launch_host(
            &self.state_dir,
            self.boot_tag(),
            session_id,
            0,
            &self.seams.faults,
            &held,
            Lookup::Retry,
        )
        .await
        {
            RecordedLaunchHost::NoRecord | RecordedLaunchHost::Gone => {
                super::LaunchEvidence::Absent
            }
            RecordedLaunchHost::Matched(..) => super::LaunchEvidence::Present,
            RecordedLaunchHost::Unresolved(error) => super::LaunchEvidence::Unresolved(
                error.context("the interrupted launch's agent process cannot be accounted for"),
            ),
        }
    }

    /// The names of the agent host sockets the runtimes on the session map
    /// drive, which nothing else may connect to (a connection would take
    /// the host over from its runtime, R-K6QFQ). By name, not path: a
    /// runtime's socket is spelled from the absolute state directory, and
    /// two spellings of one socket must never pass for two sockets.
    pub(crate) async fn held_agent_sockets(&self) -> std::collections::HashSet<HostName> {
        self.sessions
            .lock()
            .await
            .values()
            .filter_map(|entry| socket_name(entry.direct.as_ref()?.socket()))
            .collect()
    }

    /// Adopt session `session_id`'s launch when it awaits confirmation
    /// ([`awaits_confirmation`]) and this supervisor holds no runtime for
    /// it, for a keyed create retry that found the launch happened
    /// (R-JBGB5): the host its current launch record names is confirmed in
    /// the row and published with a runtime, once its tag names the session's
    /// current agent and exactly that launch (R-1PMHJ, R-HQJ57).
    ///
    /// This is how a launch whose confirmation failed while this supervisor
    /// ran (a create that could neither record its host nor end it, which
    /// publishes the session with no runtime), or which the startup reload
    /// could not settle (a socket directory refused then, say), gets its
    /// transcript and pending questions back without a supervisor restart.
    /// Adoption leaves the first prompt to checkpoint recovery (R-650Q4).
    /// Issuing it here as well could give the agent the same prompt twice.
    ///
    /// Best effort, and silent towards the caller: the retry's answer is
    /// that the session was created, which holds whatever this finds. A
    /// launch that cannot be settled now is logged and left as it was, for
    /// a later retry or the next start.
    ///
    /// Called by every keyed retry of a created session, not only the one
    /// that settles its reservation: that one may have settled it as created
    /// on a launch scope's word while the host could not be checked yet (a
    /// refused socket folder), and every later retry would otherwise skip
    /// the session for good.
    ///
    /// Never waits for the session's lifecycle claim: the caller holds the
    /// host-wide create guards, and a wait behind the session's Restart, tab
    /// open or Stop would stall every other create and Delete on the host
    /// for as long as that took. So the claim is only tried, and
    /// while anything holds it (a ticker pass included) this does nothing
    /// and the next retry or start looks again. Under the claim, no Restart
    /// or Delete of the session interleaves, and the row and the map are
    /// read again: a session that is not an unadopted launch (its row not
    /// awaiting confirmation, a runtime on its entry, or an entry of another
    /// launch) is left alone.
    ///
    /// The YOLO latch follows whose host it is: a host no runtime of this
    /// process has driven is this supervisor's first adoption of the run and
    /// may clear the latch, as the reload's runtimes do; one this process
    /// drove keeps it (R-P951M, R-3CZP5; [`Supervisor::agent_hosts_driven_here`]).
    pub(super) async fn recover_unconfirmed_direct_launch(&self, session_id: &str) {
        let Some(_lifecycle) = self.lifecycle_locks.try_claim(session_id) else {
            info!(session = %session_id,
                "a retried create left the session as it was: another operation on it is \
                 running; a later retry or the next start looks again");
            return;
        };
        // The row awaits confirmation, and the session map holds an entry of
        // that same launch with no runtime: only then is there an unadopted
        // launch to recover. A session whose runtime runs fails this, as
        // does an entry that describes another launch than the row.
        let row = match self.store.session(session_id).await {
            Ok(Some(row)) if awaits_confirmation(&row) => row,
            Ok(_) => return,
            Err(error) => {
                warn!(session = %session_id, error = %format!("{error:#}"),
                    "could not read the session to look for its unconfirmed agent host");
                return;
            }
        };
        let Some(entry) = self
            .sessions
            .lock()
            .await
            .get(session_id)
            .filter(|entry| {
                entry.direct.is_none()
                    && entry.generation == row.generation
                    // The row's own launch is then an older one than what may
                    // still run (`RunCells::recovery`).
                    && !entry.run.recovery.unreadable()
            })
            .cloned()
        else {
            return;
        };
        let held = self.held_agent_sockets().await;
        let host = match find_recorded_launch_host(
            &self.state_dir,
            self.boot_tag(),
            session_id,
            row.generation,
            &self.seams.faults,
            &held,
            Lookup::Retry,
        )
        .await
        .for_agent(row.agent_instance.as_deref())
        {
            RecordedLaunchHost::Matched(host, _) => host,
            RecordedLaunchHost::NoRecord | RecordedLaunchHost::Gone => {
                info!(session = %session_id, generation = row.generation,
                    "a retried create found no running host for its unconfirmed launch");
                return;
            }
            RecordedLaunchHost::Unresolved(error) => {
                warn!(session = %session_id, generation = row.generation,
                    error = %format!("{error:#}"),
                    "a retried create could not adopt its unconfirmed launch's agent host; \
                     leaving it for a later retry or the next start");
                return;
            }
        };
        self.adopt_verified_chat(&entry, row, host).await;
    }

    /// A retried create and a Restart that found work must both leave the
    /// chat usable. The caller holds the lifecycle claim and has dropped
    /// every probe connection before this runtime takes over the host.
    async fn adopt_verified_chat(
        &self,
        entry: &SessionEntry,
        row: crate::store::StoredSession,
        host: RecordedHost,
    ) {
        let session_id = &row.id;
        let generation = row.generation;
        let later = generation > entry.generation;
        // Recorded before the runtime is published, as a create confirms
        // before it publishes: the row then names the host for Delete,
        // Restart and the next start even if this supervisor stops first.
        let outcome = match self
            .store
            .transition(
                session_id,
                generation,
                crate::store::Transition::ConfirmRunning {
                    address: host.name.as_str().to_string(),
                },
            )
            .await
        {
            // Confirmed (or confirmed already): the launch is running.
            Ok(Some(outcome @ crate::store::LastOutcome::Running)) => outcome,
            // Only the generation fence leaves a launching row launching: a
            // newer launch owns the row, nothing was written, and this host
            // is not the run the row describes. (The claim keeps a Restart
            // out, so this is not expected; it is handled, not assumed.)
            Ok(Some(crate::store::LastOutcome::Launching)) => {
                info!(session = %session_id, generation,
                    "a newer launch owns the session's row; recovery leaves its \
                     unconfirmed host unadopted");
                return;
            }
            // A writer that needs no claim (the ticker's sentinel read, an
            // observed exit) ended the launch after the read above. The store
            // still recorded the address under that outcome, as it records a
            // rediscovered host's (`Transition::address`), and that is left
            // as it is: the host was verified as this launch's, so the row
            // now names a host that is really there, which the session's
            // Delete or Restart ends. No runtime is published for a launch
            // the row says has ended.
            Ok(Some(outcome)) => {
                info!(session = %session_id, ?outcome,
                    "an unconfirmed direct agent launch ended before recovery adopted \
                     its host; leaving it unadopted");
                return;
            }
            // Gone meanwhile, though the claim keeps Delete out: nothing to
            // publish for.
            Ok(None) => return,
            // The host is this launch's all the same, so it is adopted, and
            // the row stays launching for the next start to confirm, as a
            // Restart whose confirmation fails publishes it.
            Err(error) => {
                warn!(session = %session_id, error = %format!("{error:#}"),
                    "could not confirm a recovered direct agent launch durably; adopting it as \
                     launching");
                crate::store::LastOutcome::Launching
            }
        };
        // A host no runtime of this process has driven was left by an
        // earlier supervisor (the startup reload could not settle it), so
        // this is this supervisor's first adoption of the run, which the
        // reload's runtimes would have been: it may clear the YOLO latch
        // (R-P951M, R-3CZP5). One this process drove (a create of its own
        // that could neither confirm nor end its host) is a reconnect, and
        // keeps it.
        let after_supervisor_start = !self.agent_host_driven_here(&host.socket);
        let mut sessions = self.sessions.lock().await;
        if self.hosts_stopping() {
            return;
        }
        // The entry as it stands now, checked before any runtime exists:
        // the claim keeps lifecycle changes out, but the map is the one
        // place that says nothing adopted the host meanwhile, and a second
        // runtime would take it over from the first (R-K6QFQ). Starting the
        // runtime is synchronous, so it is started under the same lock.
        let entry = match sessions.get(session_id) {
            Some(current) if current.direct.is_none() && current.generation == entry.generation => {
                Arc::clone(current)
            }
            Some(_) | None => return,
        };
        let mut known = KnownRun::default();
        if let Some(prompts) = &entry.run.previous_prompts {
            known.recovery = prompts.as_ref().clone();
        }
        let handle = self.start_direct_runtime_as(
            session_id,
            generation,
            row.agent_instance.as_deref(),
            entry.snapshot.kind,
            &host.socket,
            after_supervisor_start,
            known,
        );
        let direct = self
            .publishable_direct(Some(DirectHost {
                handle,
                name: host.name.clone(),
                socket: host.socket.clone(),
            }))
            .map(|host| host.handle);
        let adopted = direct.is_some();
        let mut republished = super::relaunched_entry_with(
            &entry,
            entry.info.clone(),
            None,
            direct,
            generation,
            super::launch_scope_unit(session_id, generation, row.launch_scoped),
            outcome,
            row.launch_boot_ended,
        );
        if later {
            Arc::get_mut(&mut republished)
                .expect("unpublished entry")
                .run
                .recovery = super::LaunchRecovery::AwaitingFirstState;
        }
        // The entry never left the map, so its tabs are where an orderly
        // stop gathers them: unlike a Restart's republication, there is no
        // tab runtime here for `fence_republished_tabs` to fence.
        sessions.insert(session_id.to_string(), republished);
        drop(sessions);
        self.hint_sessions_changed();
        if adopted {
            info!(session = %session_id, socket = %host.socket.display(),
                "recovery adopted its unconfirmed launch's agent host");
        }
    }

    /// Confirm nothing of a failed start's launch `generation` of session
    /// `id` (a create's or a Restart's) can still serve its recorded socket,
    /// once the host the start may have left has been ended: its launch
    /// record's (`failed`) first stage fenced, then the socket looked at
    /// again ([`Self::check_recorded_agent_host`]). `Ok` when there is no
    /// record (the start never wrote one) or nothing serves the socket.
    ///
    /// Ending the host that answered settles that process only: a second
    /// stage forked before its first stage was ended can still bind the
    /// socket and start the agent after the unwind swept an empty scope and
    /// restored the previous run. The fence ends the first stage, and the
    /// second look catches a second stage that bound meanwhile, as the
    /// terminal Restart's unwind does (`confirm_failed_restart_host_gone`).
    /// A host that answers there, and a record that cannot be read or is
    /// not an agent host's, are an `Err`: something may run, so the failure
    /// is not definitive.
    async fn fence_failed_direct_start(
        &self,
        id: &str,
        generation: i64,
        failed: &LaunchArtifacts,
    ) -> anyhow::Result<()> {
        let path = failed.host();
        match read_agent_launch_record(path).await? {
            Some(record) => match self
                .check_recorded_agent_host(id, generation, path, &record)
                .await?
            {
                CheckedLaunchHost::Gone => Ok(()),
                // The connection drops here, which leaves the host as it was.
                CheckedLaunchHost::Ours { socket, .. } => {
                    warn!(socket = %socket.display(), "recorded agent host still running");
                    anyhow::bail!("the recorded agent process is still running")
                }
            },
            None if tokio::fs::try_exists(path).await.unwrap_or(true) => Err(anyhow::anyhow!(
                "the launch record {} is not an agent launch record",
                path.display()
            )),
            None => Ok(()),
        }
    }

    /// What a failed Restart of session `id` leaves when it could not confirm
    /// its new launch `generation`'s scope empty: nothing while the session
    /// exists, a pending scope cleanup (R-TTSY5) once it is gone.
    ///
    /// Only a failed sweep of a recorded scope reaches here (R-9A5TQ).
    /// A session that still exists keeps the failed generation's
    /// launch record, and its own next Restart or Delete settles that launch
    /// and sweeps its scope ([`Self::settle_earlier_agent_hosts`], or
    /// Delete's settling of every launch record (`Supervisor::session_hosts`)
    /// and its sweep of every launch scope). Only a deleted session has nothing left to do that, which is
    /// the case the startup retry is approved for (R-7NVTN); recording it
    /// for a live session would add a start-up case nobody approved. A row
    /// that cannot be read is treated as still there, as the terminal
    /// Restart treats it: its Delete still settles the launch.
    pub(super) async fn leave_failed_direct_restart_scope(&self, id: &str, generation: i64) {
        match self.store.session(id).await {
            Ok(Some(_)) => {}
            Ok(None) => {
                if let Err(error) = self
                    .store
                    .record_pending_scope_cleanup(id, generation)
                    .await
                {
                    warn!(session = %id, generation, error = %format!("{error:#}"),
                        "could not save the failed restart's scope cleanup for the next start");
                }
            }
            Err(error) => {
                warn!(session = %id, generation, error = %format!("{error:#}"),
                    "could not confirm whether this session still exists after a failed \
                     restart; leaving its scope to its next Restart or Delete");
            }
        }
    }

    /// Settle every launch but the runtime's before stopping anything.
    /// A recorded terminal always belongs to another agent. Both kinds
    /// have their running children pinned over the checked connections.
    /// The caller sweeps while the hosts still run, then ends them
    /// ([`Self::end_earlier_agent_hosts`]), which also removes the settled
    /// records. Returns the settled launches, their hosts and roots, and the
    /// running launch's generation.
    ///
    /// Another agent's host at or above `row_generation` refuses the
    /// Restart even if its child exited. An older one participates only
    /// in cleanup. Neither can supply the chat's history (R-BQ832).
    ///
    /// The running launch is the one whose recorded socket is `running`, the
    /// host the runtime the Restart replaces reads, and it is the only launch
    /// exempt (R-RZ3CE: only a host the runtime holds). That host's tag may
    /// name an earlier generation than the row's (after a Restart that
    /// failed definitively the row keeps the generation it claimed), so it
    /// is found by its socket, not by the row's generation. The Restart ends
    /// that host itself once the new one is published, so the transcript
    /// stays viewable if the Restart fails.
    ///
    /// The others are launches nothing but this and Delete names again: a
    /// failed earlier Restart's (R-SQ6T4), whose row went back to the
    /// previous run, and after an ambiguous failed Restart, which left the
    /// row on the new launch, the previous run's host. With no runtime
    /// (`running` is `None`), the row's own launch is one of them too: an
    /// unconfirmed launch the reload or a retried create could not adopt
    /// (R-1PMHJ), whose first stage may still be starting its agent or whose
    /// host may run one. No runtime reads that host, so it is settled like
    /// any other rather than left to run beside the new agent on the same
    /// conversation; the caller may still read its transcript over the kept
    /// connection ([`Self::read_newest_settled_host`]). `Err` names the
    /// first host that may still run (or whose running child, or whose
    /// launch record, this build cannot read), and the Restart is refused
    /// before anything stops or starts, as Delete keeps the session; the
    /// hosts checked before it are left running with their records, since
    /// none was ended.
    ///
    /// For Replace, a verified spare contributes a sweep root even
    /// without a work reading. Leave the listed run to the caller.
    pub(super) async fn settle_earlier_agent_hosts(
        &self,
        id: &str,
        row_generation: i64,
        agent_instance: Option<&str>,
        running: Option<&Path>,
        replace: Option<(
            &ReplaceRequest,
            &crate::service::session_hosts::LaunchFiles,
            &SessionEntry,
        )>,
    ) -> anyhow::Result<EarlierLaunches> {
        let files = match replace {
            Some((_, files, _)) => files.clone(),
            None => self.launch_files_of(id).await?,
        };
        let cleanup = replace
            .filter(|(request, _, _)| request.allow_unknown && request.source != Source::Bulk);
        let replace = replace.map(|(request, _, _)| request);
        let mut spares = crate::service::session_hosts::LaunchFiles::default();
        let mut earlier = EarlierLaunches {
            discard_unreadable: replace
                .filter(|request| request.allow_unknown)
                .map(|request| request.source),
            highest: files.highest,
            retire_profiles: files.has_profile_record,
            ..Default::default()
        };
        let records = super::host_restart::restart_records(files.records, None).await;
        if records
            .iter()
            .any(|(_, _, record)| matches!(record, Ok(SessionRecord::Terminal(_))))
        {
            // A terminal's shim can still write a profile between the
            // directory listing and the sweep that stops it.
            earlier.retire_profiles = true;
            crate::hosts::existing_hosts_dir(&std::path::absolute(&self.state_dir)?)?;
        }
        for (generation, path, record) in records {
            let record = record.map_err(|error| {
                warn!(record = %path.display(), %error, "unreadable agent launch record");
                super::RequestError::new(
                    super::ErrorKind::Conflict,
                    format!(
                        "Nothing was {}. {}",
                        RefusedAction::relaunch(replace).verb(),
                        crate::service::session_hosts::damaged_record_message(&path, true)
                    ),
                )
            })?;
            let result = match record {
                SessionRecord::Terminal(record) => {
                    self.settle_terminal_for_chat(
                        id,
                        row_generation,
                        generation,
                        (&path, &record),
                        &mut earlier,
                        replace,
                    )
                    .await
                }
                SessionRecord::Agent(record) => {
                    // Only a name comparison, so the unchecked path: the running
                    // launch is exempt from settling whatever shape the socket
                    // directory is in, and every launch that is settled has the
                    // directory checked there, before its host is contacted. Only
                    // the host the runtime holds is exempt, never a record by its
                    // generation: with no runtime the row's own launch is settled
                    // here like every other.
                    let socket = agent_socket_path(&self.state_dir, &record.socket)?;
                    if running.is_some_and(|running| running.file_name() == socket.file_name()) {
                        earlier.running = Some(generation);
                        continue;
                    }
                    self.settle_chat_launch(
                        id,
                        row_generation,
                        generation,
                        &path,
                        &record,
                        Some(RestartingChat {
                            instance: agent_instance,
                            has_runtime: running.is_some(),
                        }),
                        replace,
                    )
                    .await
                    .map(|(host, root)| {
                        earlier.hosts.extend(host);
                        earlier.roots.extend(root);
                    })
                }
            };
            if let Err(error) = result {
                if let Some((request, _, _)) = cleanup
                    && match error.downcast_ref::<NeedsCleanup>() {
                        Some(NeedsCleanup::Unreadable) => true,
                        Some(NeedsCleanup::OtherAgent) => request.source != Source::Agent,
                        Some(NeedsCleanup::LostRuntime) | None => false,
                    }
                {
                    spares.records.push(path);
                    continue;
                }
                return Err(error);
            }
            earlier.settled.push((
                generation,
                LaunchArtifacts::for_launch(&self.state_dir, id, generation).with_host(path),
            ));
        }
        if let Some((request, _, entry)) = cleanup
            && !spares.records.is_empty()
        {
            // Use the same preflight and scope coverage as for a lost
            // agent. Keep the verified connections through the common
            // sweep, including when a chat checkpoint still needs reading.
            let mut hosts = self
                .replacement_hosts(entry, spares, request.source != Source::Agent)
                .await?;
            hosts.exclude_chat_runtime();
            earlier.highest = earlier.highest.max(hosts.highest);
            earlier.roots.append(&mut hosts.roots);
            let mut scopes = self.lost_agent_scopes(id).await?;
            scopes.extend(
                hosts
                    .generations
                    .iter()
                    .copied()
                    .chain([row_generation])
                    .filter_map(|generation| crate::scope::unit_name(id, generation)),
            );
            earlier.unreadable_scopes = Some(scopes);
            earlier.spares = Some(Box::new(hosts));
        }
        Ok(earlier)
    }

    /// Only an exact agent tag permits ending a terminal left by an
    /// earlier launch. Reuse Delete's shutdown path only after Restart's
    /// stricter checks (R-RZ3CE, R-JTD92, R-9QPBX).
    /// The caller checks the terminal directory. settle_unheld_terminal
    /// checks ownership before the starter fence and again at contact.
    async fn settle_terminal_for_chat(
        &self,
        id: &str,
        row_generation: i64,
        generation: i64,
        (path, record): (&Path, &super::host_launch::LaunchHostRecord),
        earlier: &mut EarlierLaunches,
        replace: Option<&ReplaceRequest>,
    ) -> anyhow::Result<()> {
        use super::AtRecordedSocket;
        use crate::service::session_hosts::RecordedHost;

        let socket = self.recorded_socket(record)?;
        let (mut connection, info) = match self
            .settle_unheld_terminal(
                id,
                record,
                &socket,
                false,
                |why| {
                    super::RequestError::new(
                        super::ErrorKind::Conflict,
                        format!(
                            "Nothing was {}. The launch record at {} points to {why}",
                            RefusedAction::relaunch(replace).verb(),
                            path.display()
                        ),
                    )
                },
                anyhow::Error::msg,
            )
            .await?
        {
            AtRecordedSocket::Gone => {
                self.remove_ended_socket(&socket).await;
                return Ok(());
            }
            AtRecordedSocket::Answered { connection, info } => (connection, info),
            AtRecordedSocket::NoAnswer(_) | AtRecordedSocket::NoInfo { .. }
                if replace.is_some() =>
            {
                return Err(NeedsCleanup::Unreadable.into());
            }
            AtRecordedSocket::NoAnswer(error) => return Err(error.into()),
            AtRecordedSocket::NoInfo { error, .. } => return Err(error.into()),
        };
        let tag = match HostTag::decode(&info.tag) {
            Ok(tag) if tag.session_id == id => tag,
            Err(_) if replace.is_some() => return Err(NeedsCleanup::Unreadable.into()),
            other => anyhow::bail!(recorded_agent_mismatch(&other, id)),
        };
        if !matches!(tag.role, HostRole::Agent { generation: found, .. } if found == generation) {
            return Err(SessionHostUnsettled(
                "another process from this session answered instead".to_string(),
            )
            .into());
        }
        if generation >= row_generation {
            if replace.is_some() {
                return Err(super::host_restart::other_agent_replace_refusal());
            }
            return Err(super::RequestError::new(
                super::ErrorKind::Conflict,
                super::other_agent_restart_refusal(info.child_exit.is_some()),
            )
            .into());
        }
        let (child, info) = pin_child(&mut *connection).await?;
        match child {
            Child::Running(root) => {
                earlier.roots.push(root);
            }
            Child::Reaped => {}
            Child::Unpinned => {
                anyhow::bail!(
                    "process {} is still running and couldn't be checked",
                    info.child_pid
                )
            }
        }
        earlier.terminals.push((
            generation,
            RecordedHost::Ours {
                socket,
                connection,
                tag,
                info,
            },
        ));
        Ok(())
    }

    /// Both kinds of relaunch settle a chat host over the same connection.
    /// A restored row can predate a replacement that nobody agreed to
    /// stop. Check that before pinning, even for a host reporting exit.
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn settle_chat_launch(
        &self,
        id: &str,
        row_generation: i64,
        generation: i64,
        path: &Path,
        record: &AgentLaunchRecord,
        chat: Option<RestartingChat<'_>>,
        replace: Option<&ReplaceRequest>,
    ) -> anyhow::Result<(Option<EarlierHost>, Option<ProcessRoot>)> {
        let socket = agent_socket_path(&self.state_dir, &record.socket)?;
        let connection_refusal = |why: &str| {
            let status = if chat.as_ref().is_some_and(|chat| chat.has_runtime) {
                "That process belongs to an earlier run and may still be running"
            } else {
                "That process may still be running"
            };
            anyhow::Error::new(super::RequestError::new(
                super::ErrorKind::Conflict,
                format!(
                    "{why}. {status}, so nothing was {}. Try again.",
                    RefusedAction::relaunch(replace).verb()
                ),
            ))
        };
        let settled = match self
            .check_recorded_agent_host(id, generation, path, record)
            .await
            .map_err(|error| {
                // Keep Restart's explanation of an unreachable chat out
                // of the rollback path, which needs launch diagnostics.
                match error.downcast::<AgentUnreachable>() {
                    Ok(_) if replace.is_some() => NeedsCleanup::Unreadable.into(),
                    Ok(AgentUnreachable(error)) => {
                        connection_refusal(conversation_connect_error(&socket, error))
                    }
                    Err(other) => other,
                }
            })? {
            CheckedLaunchHost::Gone => (None, None),
            CheckedLaunchHost::Ours {
                socket,
                mut connection,
                role,
                exited,
            } => {
                let same_agent = chat
                    .as_ref()
                    .is_some_and(|chat| role.is_agent_instance(chat.instance));
                if !same_agent && generation >= row_generation {
                    if replace.is_some() {
                        return Err(super::host_restart::other_agent_replace_refusal());
                    }
                    return Err(super::RequestError::new(
                        super::ErrorKind::Conflict,
                        super::other_agent_restart_refusal(exited),
                    )
                    .into());
                }
                // The connection started no stream and sent no input,
                // so no record can come before an `Info` reply.
                let (child, info) = pin_child(&mut *connection)
                    .await
                    .map_err(|error| connection_refusal(conversation_read_error(&socket, error)))?;
                let root = match child {
                    Child::Running(root) => Some(root),
                    Child::Reaped => None,
                    Child::Unpinned => {
                        warn!(record = %path.display(), pid = info.child_pid, "unreadable agent child");
                        anyhow::bail!(
                            "Farhelm could not check the agent (process {}), so its process \
                             tree could not be confirmed ended",
                            info.child_pid
                        )
                    }
                };
                (
                    Some(EarlierHost {
                        same_agent,
                        generation,
                        socket,
                        connection: *connection,
                        info,
                    }),
                    root,
                )
            }
        };
        info!(session = %id, generation, socket = %socket.display(),
                "checked a recorded launch's agent host before a restart");
        Ok(settled)
    }

    /// The transcript and consent reading from the newest host of the
    /// agent in `entry`, or `None` when the transcript is not to
    /// be had from one (R-BQ832). `old` is the runtime the Restart replaces.
    ///
    /// A Restart that failed without its cleanup being confirmed leaves the
    /// session on a launch that was never confirmed, with nothing following
    /// the previous run, while that run's host lives on under its launch
    /// record. This is where its conversation is brought back. The newest host
    /// is enough: every launch starts from a checkpoint that already holds the
    /// transcript before it, so reading several would show things twice.
    ///
    /// Only that state qualifies. With a confirmed launch, or a runtime that
    /// had a run in hand ([`DirectAgentHandle::followed_a_run`]), an older
    /// host still recorded would bring back a history without the last run's
    /// part, and nothing would show the hole. The row's empty address is what
    /// says the launch was never confirmed (R-HSF8C), and not its outcome: a
    /// Stop records an exit over `Launching` and leaves the address empty.
    /// An entry that stands for a later launch the start could not read counts
    /// as unconfirmed too, although the stored row still has the address of
    /// the launch an older database described (R-6EKEX).
    ///
    /// The host is read before anything stops, over the connection the settle
    /// kept (R-K6QFQ), and becomes [`EarlierLaunches::carried`]. A refusal
    /// drops every probe connection. A working agent then gets a runtime
    /// on its verified socket (R-BQ832). A lost connection calls for a retry before suggesting
    /// Delete, which may need an extra warning (R-1P2ZG, R-JGQCF).
    /// Starting without the history would lose it silently.
    ///
    /// Prompts `old` still held are added to the ones the host's run held,
    /// so the new run names them all as not delivered.
    async fn read_newest_settled_host(
        &self,
        entry: &SessionEntry,
        old: Option<&DirectAgentHandle>,
        earlier: &mut EarlierLaunches,
        action: RefusedAction,
    ) -> anyhow::Result<Option<(CarriedRun, ClosingReading)>> {
        use super::{ErrorKind, RequestError};
        let id = &entry.info.id;
        if old.is_some_and(DirectAgentHandle::followed_a_run) {
            return Ok(None);
        }
        let Some(newest) = (0..earlier.hosts.len())
            .filter(|at| earlier.hosts[*at].same_agent)
            .max_by_key(|at| earlier.hosts[*at].generation)
        else {
            return Ok(None);
        };
        // The caller holds the session's lifecycle claim, so no other
        // Restart or Stop moves the row between this and the sweep.
        let confirmed = self
            .store
            .session(id)
            .await
            .context("reading this session's saved state")?
            .is_none_or(|row| !row.terminal_address.is_empty());
        if confirmed && !entry.run.recovery.unreadable() {
            return Ok(None);
        }
        let EarlierHost {
            generation,
            socket,
            connection,
            info,
            ..
        } = earlier.hosts.swap_remove(newest);
        let process = connection.peer();
        // An earlier generation was swept before its replacement could be
        // claimed. That sweep can explain an exit still waiting in the journal.
        let user_ended =
            generation < entry.generation || stopped_by_user(&entry.run.outcome.lock().unwrap());
        let read = read_host_run(
            connection,
            &info,
            entry.snapshot.kind,
            SETTLED_HOST_READ_LIMIT,
            user_ended,
        )
        .await;
        let (mut run, reading) = match read {
            Ok(run) => run,
            Err(unread) => {
                warn!(session = %id, generation, socket = %socket.display(), ?unread,
                    "could not read the earlier agent host whose transcript a restart needs");
                if earlier.discard_unreadable == Some(super::replace::Source::Bulk) {
                    return Err(RequestError::bulk_unverified().into());
                }
                if earlier.discard_unreadable.is_some() {
                    if earlier.unreadable_scopes.is_none() {
                        earlier.unreadable_scopes = Some(self.lost_agent_scopes(id).await?);
                    }
                    earlier.carried = Some(CarriedHost {
                        generation,
                        socket,
                        process,
                        keep_until_publish: false,
                    });
                    return Ok(None);
                }
                if action == RefusedAction::Replace {
                    return Err(NeedsUnknownConsent.into());
                }
                // No need to check undeletable_direct_host here. A runtime
                // that refused its host for good already failed
                // direct_restart_may_stop, and we only get here if no
                // runtime followed the run.
                let shown = crate::service::status::entry_info(entry);
                let message = unread_chat_refusal(&shown, unread, action);
                return Err(RequestError::new(ErrorKind::Conflict, message).into());
            }
        };
        // Tidied here already, so that a run holding only what a Restart
        // never shows (its metadata, say) counts as one without history.
        run.transcript = tidy_carried(run.transcript);
        let keep_until_publish = run.has_history() || run.interrupted_load.is_some();
        // The old runtime may have accepted something this host never
        // saw. Count a prompt only once even if both copies have it.
        if let Some(prompts) = entry.previous_prompts() {
            run.include_missing(&prompts);
        }
        info!(session = %id, generation, socket = %socket.display(),
            "carrying the transcript of an earlier launch's agent host into a restart");
        earlier.carried = Some(CarriedHost {
            generation,
            socket,
            process,
            keep_until_publish,
        });
        Ok(Some((run, reading)))
    }

    /// A recovered launch gets its session back even though the relaunch was
    /// refused. Failure to move the row leaves the host alone and keeps the
    /// original refusal. A later attempt can inspect the same record again.
    async fn reconnect_working_chat(&self, entry: &SessionEntry, host: CarriedHost) {
        let id = &entry.info.id;
        let Some(name) = socket_name(&host.socket) else {
            return;
        };
        if host.generation < entry.generation || entry.direct.is_some() || !self.may_record() {
            return;
        }
        let result = if host.generation > entry.generation {
            self.store
                .adopt_later_launch(
                    id,
                    entry.generation,
                    host.generation,
                    !self.seams.scopes.is_disabled(),
                )
                .await
        } else {
            self.store.session(id).await
        };
        match result {
            Ok(Some(row)) if row.generation == host.generation => {
                self.adopt_verified_chat(
                    entry,
                    row,
                    RecordedHost {
                        name,
                        socket: host.socket,
                    },
                )
                .await;
            }
            Err(error) => {
                warn!(session = %id, error = %format!("{error:#}"), "could not record the recovered chat")
            }
            Ok(_) => {}
        }
    }

    /// Fence the starter and return the connection verified for this
    /// exact launch. The startup retry of a deleted session has no agent
    /// ID to compare. Restart checks the returned role before using the
    /// host. Restart sweeps before shutdown and startup can
    /// shut down immediately. Both must use that connection because
    /// a different host can take the address. Never displace a runtime
    /// already using it. Only absence permits removing the socket file.
    ///
    /// Only a different launch or tab of this session gets
    /// [`SessionHostUnsettled`]. Guarded Delete can end that host but
    /// shares every other check, including the shutdown itself. Preserve
    /// [`NotReached::Refused`] through rollback because even unconditional
    /// Delete cannot override ownership. It can use a verified signal
    /// against a host that doesn't answer (R-JTD92).
    async fn check_recorded_agent_host(
        &self,
        session_id: &str,
        generation: i64,
        path: &Path,
        record: &AgentLaunchRecord,
    ) -> anyhow::Result<CheckedLaunchHost> {
        let socket = record.socket_in(&self.state_dir)?;
        let held = self.sessions.lock().await.values().any(|entry| {
            entry
                .direct
                .as_ref()
                .is_some_and(|direct| direct.socket().file_name() == socket.file_name())
        });
        if held {
            warn!(record = %path.display(), "recorded agent host already held");
            return Err(NotReached::Refused(
                "a session is already using the recorded agent process".into(),
            )
            .into());
        }
        super::host_launch::fence_starter(record.starter, &socket, &self.seams.faults)
            .await
            .map_err(|why| starter_unconfirmed(path, record, &why))?;
        let (connection, info) = match AgentConnection::connect_with(
            &socket,
            ClientDeadlines::default(),
        )
        .await
        {
            Err(ConnectError::Gone(_)) => {
                self.remove_ended_socket(&socket).await;
                return Ok(CheckedLaunchHost::Gone);
            }
            Err(error) => {
                warn!(record = %path.display(), error = %agent_connect_problem(&error), "agent host unavailable");
                return Err(anyhow::Error::new(AgentUnreachable(error))
                    .context("the recorded agent process cannot be read"));
            }
            Ok(connected) => connected,
        };
        // A refusal whose host Delete would end where the settle does not
        // (another launch's or a tab's host of this session) is marked as
        // such, so the Restart's refusal may name Delete there and nowhere
        // else (`SessionHostUnsettled`). This launch's own host is ended
        // by the caller exactly as Delete would end it, so an end that fails
        // there would fail for Delete too, and its error stays unmarked.
        match HostTag::decode(&info.tag) {
            Ok(tag)
                if tag.session_id == session_id
                    && matches!(tag.role, HostRole::Agent { generation: found, .. } if found == generation) =>
            {
                Ok(CheckedLaunchHost::Ours {
                    socket,
                    connection: Box::new(connection),
                    role: tag.role,
                    exited: info.child_exit.is_some(),
                })
            }
            Ok(tag) if tag.session_id == session_id => {
                warn!(record = %path.display(), ?tag, "agent tag identifies another launch or tab");
                Err(SessionHostUnsettled(
                    "another process from this session answered instead".to_string(),
                )
                .into())
            }
            tag => {
                warn!(record = %path.display(), ?tag, "agent tag does not identify the session");
                Err(NotReached::Refused(recorded_agent_mismatch(&tag, session_id).into()).into())
            }
        }
    }

    /// Stop session `entry`'s agent tree before a direct Restart starts its
    /// new host: the recorded scope (and the main launch's derived unit), the
    /// running launch's derived unit when it is not the row's generation's,
    /// and the scope of every launch
    /// [`Self::settle_earlier_agent_hosts`] settled, are swept together,
    /// while the settled launches' hosts still run; the caller ends them
    /// only once this is confirmed ([`Self::end_earlier_agent_hosts`]). A
    /// sweep that cannot be confirmed leaves those hosts and their records
    /// as they were, so the next Restart or Delete settles those launches
    /// again and pins their children anew.
    ///
    /// The settled scopes belong here because a failed Restart's sweep of
    /// its new scope is what left them (R-SQ6T4): an agent the failed
    /// launch forked may still run there. The
    /// running launch's unit is named too because it need not be the row's:
    /// after a definitively failed Restart and a supervisor restart, the
    /// reloaded entry's scope follows the generation the row claimed, while
    /// the agent still runs in its own launch's unit.
    ///
    /// The sweep is rooted, as a terminal Restart's is (R-KQHJK, R-6EZDQ),
    /// at `running`, the running agent's process as the replaced runtime
    /// pinned it, which the caller read and checked
    /// (`DirectAgentHandle::pinned_child_root`) once it had settled the
    /// earlier hosts and closed that runtime, and at the settled launches'
    /// children
    /// ([`EarlierLaunches::roots`]). The sweep's own root validation
    /// rechecks each against the process table at use. Without them a
    /// launch with no confirmed scope would reach only processes whose
    /// marker can still be read, and the agent's unmarked foreground tree
    /// would run on beside the new agent resuming the same conversation
    /// (R-VWAAM).
    ///
    /// A container that Podman could not confirm stopped gives the session's
    /// notification here, against the launch the new one has yet to replace,
    /// also when the sweep is refused (R-WJ1HG, R-RZNNN).
    pub(super) async fn sweep_before_direct_restart(
        &self,
        entry: &SessionEntry,
        earlier: &EarlierLaunches,
        running: Option<ProcessRoot>,
    ) -> anyhow::Result<()> {
        let id = &entry.info.id;
        let mut units =
            super::ScopeUnits::recorded(entry.scope.clone()).with_main_launch(&entry.info.launch);
        if let Some(scopes) = &earlier.unreadable_scopes {
            units.extend_derived(scopes.iter().cloned());
            units.require_sweep();
        }
        units.extend_derived(
            earlier
                .settled
                .iter()
                .map(|(generation, _)| *generation)
                .chain(
                    earlier
                        .running
                        .filter(|running| *running != entry.generation),
                )
                .filter_map(|generation| crate::scope::unit_name(id, generation)),
        );
        self.sweep_agent_roots(
            entry,
            units,
            running.into_iter().chain(earlier.roots.iter().copied()),
        )
        .await
    }

    /// Sweep only agent processes. Keep the pinned identities until
    /// scope and portable cleanup have both had a chance to run.
    pub(super) async fn sweep_agent_roots(
        &self,
        entry: &SessionEntry,
        mut units: super::ScopeUnits,
        roots: impl Iterator<Item = ProcessRoot>,
    ) -> anyhow::Result<()> {
        units.normalize();
        let reaped = crate::service::sweep::reap_process_tree_on_start(
            &self.seams.scopes,
            units,
            roots.map(|root| (root.pid, root.start)),
            &entry.info.id,
            &super::SweepTarget::AgentOnly,
            None,
            || {
                if let Some(direct) = &entry.direct {
                    direct.mark_user_ended();
                }
            },
        )
        .await;
        self.notify_podman_cleanup(entry, super::Reaped::from_result(&reaped))
            .await;
        reaped.map(drop)
    }

    /// A chat host can exit after the sweep but before acknowledging
    /// shutdown. Both Restarts can retire its record once absence is
    /// confirmed. Otherwise leave the record for another attempt.
    pub(super) async fn end_settled_chat_host(&self, host: EarlierHost) -> Result<(), String> {
        match self
            .shut_down_agent_host(&host.socket, host.connection)
            .await
        {
            Err(_) if self.agent_host_confirmed_gone(&host.socket).await => Ok(()),
            result => result,
        }
    }

    /// End the settled launches' hosts a Restart kept running through its
    /// sweep ([`EarlierLaunches::hosts`]), each over the connection its tag
    /// was checked on, and remove the settled records whose launch has
    /// nothing left running: the gone ones and those whose host is now
    /// ended. Called only once [`Self::sweep_before_direct_restart`] is
    /// confirmed, so every child was reaped from its pinned root while its
    /// host still ran.
    ///
    /// The host whose transcript the Restart carries is not among them
    /// ([`EarlierLaunches::carried`]), and its record stays with it: without
    /// the record a Restart after this one failed could not find the host.
    ///
    /// As Delete counts them (R-BYFGV), a host whose shutdown over its
    /// connection is not confirmed counts as ended once a fresh look finds
    /// it gone. `Err` names a host that may still run: its record is kept,
    /// for the next Restart or Delete to settle, and the Restart is refused.
    pub(super) async fn end_earlier_agent_hosts(
        &self,
        id: &str,
        earlier: &mut EarlierLaunches,
    ) -> anyhow::Result<()> {
        self.end_earlier_hosts(id, earlier, None).await
    }

    /// Recheck the tag on a new connection when the first one was
    /// spent trying to read a chat that Replace is giving up on.
    async fn end_earlier_hosts(
        &self,
        id: &str,
        earlier: &mut EarlierLaunches,
        replace: Option<(&SessionEntry, bool)>,
    ) -> anyhow::Result<()> {
        let mut unended: Vec<(i64, String)> = Vec::new();
        for host in std::mem::take(&mut earlier.hosts) {
            let generation = host.generation;
            if let Err(why) = self.end_settled_chat_host(host).await {
                unended.push((generation, why));
            }
        }
        for (generation, host) in std::mem::take(&mut earlier.terminals) {
            if let Err(why) = host.end(self).await {
                unended.push((generation, why));
            }
        }
        // A host that was read but held nothing to carry goes now too. Its
        // kept connection is spent, so it is reached as a carried one is.
        if let Some(host) = earlier.carried.take_if(|host| !host.keep_until_publish) {
            let result = match replace {
                Some((entry, allow)) => {
                    self.end_agent_host_adopted_for_replace(
                        &host.socket,
                        entry,
                        host.process,
                        allow,
                    )
                    .await
                }
                None => {
                    self.end_agent_host_adopted(&host.socket, id, host.process, false)
                        .await
                }
            };
            match result {
                Ok(()) => {}
                Err(_) if self.agent_host_confirmed_gone(&host.socket).await => {}
                Err(why) => unended.push((host.generation, why)),
            }
        }
        let carried = earlier.carried.as_ref().map(|host| host.generation);
        for (generation, artifacts) in &earlier.settled {
            if carried != Some(*generation)
                && !unended.iter().any(|(unended, _)| unended == generation)
            {
                artifacts.remove_host_record_best_effort().await;
            }
        }
        match unended.into_iter().next() {
            None => Ok(()),
            Some((generation, why)) => {
                warn!(session = %id, generation, %why,
                    "a recorded launch's agent host may still run after a restart's sweep");
                anyhow::bail!("{why}")
            }
        }
    }

    /// Settle the agent host a failed Restart's launch `generation` of
    /// session `session_id` recorded, for the startup retry of the pending
    /// scope cleanup that Restart left once its session was gone
    /// (`retry_pending_scope_cleanups`, R-W2DBV, R-SQ6T4;
    /// [`Self::leave_failed_direct_restart_scope`]): `Ok` once no host can
    /// run there, `Err` (with why) when one may, which keeps the record and
    /// the obligation for a later start.
    ///
    /// The terminal path's settle cannot read an agent record (its header
    /// is refused there by design) and speaks the terminal protocol, so a
    /// direct agent's record is settled here instead, by the check a
    /// Restart's settling of earlier launches uses
    /// ([`Self::check_recorded_agent_host`]). A host tagged for exactly
    /// this launch is the replacement the obligation was left for; it has
    /// already started its agent, so it is shut down now over the checked
    /// connection, before the caller's sweep rather than after it as a
    /// terminal replacement is. The order does not matter for what is
    /// retired: the obligation still goes only once both the host's end and
    /// the sweep are confirmed.
    ///
    /// Its child is not pinned: this sweep takes no roots
    /// (`retry_pending_scope_cleanups`), for a terminal host's record as
    /// for this one, and a pin that refused (a child that cannot be read)
    /// would keep a deleted session's replacement running, and the
    /// obligation retried, at every start.
    pub(super) async fn settle_failed_direct_restart_host(
        &self,
        session_id: &str,
        generation: i64,
        artifacts: &LaunchArtifacts,
    ) -> anyhow::Result<()> {
        let Some(record) = read_agent_launch_record(artifacts.host()).await? else {
            anyhow::bail!(
                "the failed restart's launch record {} is not an agent launch record",
                artifacts.host().display()
            );
        };
        match self
            .check_recorded_agent_host(session_id, generation, artifacts.host(), &record)
            .await?
        {
            CheckedLaunchHost::Gone => {}
            CheckedLaunchHost::Ours {
                socket, connection, ..
            } => self
                .shut_down_agent_host(&socket, *connection)
                .await
                .map_err(anyhow::Error::msg)?,
        }
        info!(session = %session_id, generation, "settled a failed restart's agent host");
        Ok(())
    }

    /// Close every direct agent's runtime on the session map, for an
    /// orderly stop (module docs, "Orderly stop"), and wait up to `deadline`
    /// for each to have let go of its host. Called once the stop has set
    /// `stopping` (under the map's lock), so no runtime is added afterwards
    /// except through [`Self::publishable_direct`], which closes it.
    pub(crate) async fn close_direct_agents(&self, deadline: tokio::time::Instant) {
        let handles: Vec<DirectAgentHandle> = match tokio::time::timeout_at(deadline, async {
            self.sessions
                .lock()
                .await
                .values()
                .filter_map(|entry| entry.direct.clone())
                .collect()
        })
        .await
        {
            Ok(handles) => handles,
            Err(_) => {
                warn!("could not read the sessions to close their direct agents before exit");
                return;
            }
        };
        for handle in &handles {
            handle.close_for_stop(Some(deadline));
        }
        // A runtime whose host has gone ended its task already and stays
        // `Gone`: it holds no host, so it counts as let go.
        for handle in handles {
            let mut watch = handle.subscribe_status();
            let closed = tokio::time::timeout_at(
                deadline,
                watch.wait_for(|status| matches!(status.link, Link::Closed { .. } | Link::Gone)),
            )
            .await;
            if closed.is_err() {
                warn!("a direct agent's runtime did not finish closing before exit");
            }
        }
    }

    /// End the agent host at `socket`, which must carry session
    /// `session_id`'s tag, and remove the socket file it leaves: for Delete,
    /// a Restart's old host and a failed start's leftover.
    ///
    /// Connecting takes the host over from any runtime still connected
    /// (the callers close the session's runtime first). The host is asked to
    /// shut down over that connection, which ends its child's process group
    /// with SIGHUP (`crates/agent-host/CONTRACT.md`); the caller's process
    /// sweep reaches whatever outlives that. It counts as ended only once
    /// its process (or socket) is gone, and is otherwise ended with the
    /// verified signal ([`Self::shut_down_agent_host`], R-SCC4F). A socket
    /// nothing serves is already ended. A host with another session's tag or
    /// an unreadable tag is never shut down or signalled, and one that gives
    /// no usable answer is signalled only in the cases below. Otherwise
    /// `Err` says why it may still run, and the caller keeps what it would
    /// otherwise remove. Every wait is bounded by the client's deadlines and
    /// the end wait.
    ///
    /// Nothing is contacted while the socket's directory fails its check
    /// (`crate::hosts::check_agent_socket`): that is an `Err` too, never an
    /// end (R-9K9QQ). Some callers pass a runtime's socket rather than one
    /// they looked up through [`checked_agent_socket`] (a Restart's old
    /// host, a failed start's leftover), so the check is made here for all.
    ///
    /// Delete and Restart can still end an unresponsive host by verified
    /// signal to the adopted process. A failed create can also supply a
    /// peer it verified before the child check failed (R-KQHJK, R-BY6RJ).
    /// Never touch a host that answers with a foreign or unreadable tag,
    /// even after a successful adoption (R-EEMBV, R-HADPJ).
    ///
    /// Without an adoption, only unconditional Delete can use the peer
    /// found at the recorded socket when the host doesn't answer. Only
    /// that caller passes `signal_found` (R-JTD92, R-FYA95).
    pub(crate) async fn end_agent_host_adopted(
        &self,
        socket: &Path,
        session_id: &str,
        adopted: Option<HostProcess>,
        signal_found: bool,
    ) -> Result<(), String> {
        self.try_end_agent_host(socket, session_id, adopted, signal_found, None)
            .await
            .map_err(|error| format!("{error:#}"))
    }

    /// A new connection may answer for a different launch. Replace
    /// never ends tabs, and only the app can authorize stopping another
    /// agent at this generation or later.
    pub(crate) async fn end_agent_host_adopted_for_replace(
        &self,
        socket: &Path,
        entry: &SessionEntry,
        adopted: Option<HostProcess>,
        allow_other_agent: bool,
    ) -> Result<(), String> {
        self.try_end_agent_host(
            socket,
            &entry.info.id,
            adopted,
            true,
            Some((entry, allow_other_agent)),
        )
        .await
        .map_err(|error| format!("{error:#}"))
    }

    /// [`Self::end_agent_host_adopted`] with no process to fall back on,
    /// for a test's cleanup.
    #[cfg(test)]
    pub(crate) async fn end_agent_host(
        &self,
        socket: &Path,
        session_id: &str,
    ) -> Result<(), String> {
        self.end_agent_host_adopted(socket, session_id, None, false)
            .await
    }

    /// Preserve an ownership refusal across a failed start's second
    /// connection. Ordinary teardown only needs its explanation.
    async fn try_end_agent_host(
        &self,
        socket: &Path,
        session_id: &str,
        adopted: Option<HostProcess>,
        signal_found: bool,
        replace: Option<(&SessionEntry, bool)>,
    ) -> anyhow::Result<()> {
        match self.session_agent_host(socket, session_id).await {
            Ok(Some((connection, info))) => {
                if let Some((entry, allow_other_agent)) = replace {
                    let tag =
                        HostTag::decode(&info.tag).map_err(|error| anyhow::anyhow!("{error}"))?;
                    let HostRole::Agent { generation, .. } = tag.role else {
                        anyhow::bail!("The agent process belongs to a terminal tab.");
                    };
                    if !allow_other_agent
                        && generation >= entry.generation
                        && !tag.role.is_agent_instance(entry.agent_instance.as_deref())
                    {
                        return Err(NeedsCleanup::OtherAgent.into());
                    }
                }
                self.shut_down_agent_host(socket, connection)
                    .await
                    .map_err(anyhow::Error::msg)
            }
            Ok(None) => Ok(()),
            Err(NotReached::NoAnswer { why, peer }) => {
                let target = adopted.or(peer.filter(|_| signal_found));
                match target {
                    Some(process) => self
                        .signal_agent_host(socket, &process, &why)
                        .await
                        .map_err(anyhow::Error::msg),
                    None => Err(anyhow::Error::msg(why)),
                }
            }
            Err(refusal) => Err(refusal.into()),
        }
    }

    /// The connection [`Self::end_agent_host_adopted`] and
    /// [`Self::end_agent_host_rooted`] end the host at `socket` over, once
    /// it is checked to be session `session_id`'s, with the reply that
    /// verified the tag. That reply may already establish the agent's
    /// exit even if the host never answers again. `None` when nothing
    /// serves the socket (recorded as ended, its file removed), `Err` when
    /// the socket directory is refused, the host does not answer usefully,
    /// or its tag is not the session's, each leaving it alone.
    async fn session_agent_host(
        &self,
        socket: &Path,
        session_id: &str,
    ) -> Result<Option<(AgentConnection, agent_host::protocol::Info)>, NotReached> {
        if let Err(refused) = crate::hosts::check_agent_socket(socket) {
            warn!(socket = %socket.display(), %refused, "refused agent socket");
            return Err(NotReached::Folder(refused));
        }
        let (connection, info) = match AgentConnection::connect_with(
            socket,
            ClientDeadlines::default(),
        )
        .await
        {
            Ok(connected) => connected,
            Err(ConnectError::Gone(_)) => {
                self.agent_host_found_gone(socket).await;
                return Ok(None);
            }
            Err(error) => {
                let peer = match &error {
                    ConnectError::Busy { peer } | ConnectError::Unavailable { peer, .. } => *peer,
                    ConnectError::Gone(_) => None,
                };
                warn!(socket = %socket.display(), error = %agent_connect_problem(&error), "agent host unavailable");
                return Err(NotReached::NoAnswer {
                    why: format!(
                        "Farhelm couldn't communicate with the agent process: {}",
                        connect_cause(&error)
                    ),
                    peer,
                });
            }
        };
        if let Some(why) = agent_host_tag_refusal(&info.tag, session_id) {
            warn!(socket = %socket.display(), %why, "agent tag refused");
            return Err(NotReached::Refused(format!("the agent process {why}")));
        }
        Ok(Some((connection, info)))
    }

    /// [`Self::end_agent_host_adopted`] that first pins the host's child over the
    /// connection it ends the host over (`hosts::terminal::pin_child`), and
    /// returns that child if it ran, beside whether the host ended: for a
    /// caller whose sweep comes after the end (the new host of a failed
    /// create or Restart).
    /// Ending the host only hangs up its child's process group, so a child
    /// that ignored the hangup, or kept no marker, is reached only from this
    /// root (R-KQHJK, R-SB991). An end that could not be confirmed gives the
    /// root too, since that child can outlive its host. A fresh look comes
    /// before calling it unconfirmed: a host found gone then counts as ended.
    ///
    /// A host already gone or one that reported its child's exit gives
    /// `Ok(None)`. If it reported a running child and the check failed,
    /// the child gives `Err` even if the host has since died. Its child
    /// could have survived it (R-TMNM3). A failed Restart leaves such
    /// a host alone. A failed create tries to end it with the identity
    /// the tag check established.
    async fn end_agent_host_rooted(
        &self,
        socket: &Path,
        session_id: &str,
        mode: UnreadChild,
    ) -> EndedStart<anyhow::Error> {
        use UnreadChild::{EndUnreadHost, LeaveUnreadHost};

        // A failed Shutdown or signal may have raced the host's exit.
        // A fresh look can settle the host, never its unread child.
        let confirm = async |ended: anyhow::Result<()>| match ended {
            Err(_) if self.agent_host_confirmed_gone(socket).await => Ok(()),
            ended => ended,
        };
        let (mut connection, first) = match self.session_agent_host(socket, session_id).await {
            Ok(Some(connected)) => connected,
            Ok(None) => {
                return EndedStart {
                    ended: Ok(()),
                    child: Ok(None),
                };
            }
            Err(why) => {
                let child = Err(match &why {
                    NotReached::Folder(folder) => {
                        folder.unsafe_folder().unwrap_or_else(|| folder.to_string())
                    }
                    _ => why.to_string(),
                });
                // A briefly busy host can still answer on the second try.
                // No peer has been verified, so the retry needs its own tag.
                let ended = match mode {
                    LeaveUnreadHost => Err(why.into()),
                    EndUnreadHost => {
                        let retry = self
                            .try_end_agent_host(socket, session_id, None, false, None)
                            .await;
                        // A failed retry cannot disprove an earlier mismatch.
                        confirm(retry.map_err(|error| match why {
                            NotReached::Refused(_) => why.into(),
                            _ => error,
                        }))
                        .await
                    }
                };
                return EndedStart { ended, child };
            }
        };
        // This connection started no stream and sent no input, so no
        // record can come before an `Info` reply.
        let child = match pin_child(&mut connection).await {
            Ok((Child::Running(root), _)) => Ok(Some(root)),
            Ok((Child::Reaped, _)) => Ok(None),
            Ok((Child::Unpinned, info)) => {
                warn!(socket = %socket.display(), pid = info.child_pid, "unreadable agent child");
                let why = format!(
                    "Farhelm could not check the agent (process {}), so its process tree \
                     could not be confirmed ended",
                    info.child_pid
                );
                match mode {
                    LeaveUnreadHost => {
                        return EndedStart {
                            ended: Err(anyhow::anyhow!(
                                "{why}. Farhelm left the agent process running"
                            )),
                            child: Err(why),
                        };
                    }
                    EndUnreadHost => Err(why),
                }
            }
            Err(error) => {
                // Only this peer answered with the session's tag. A new
                // connection that times out might be to a different process.
                let verified = connection.peer();
                drop(connection);
                warn!(socket = %socket.display(), error = %agent_client_problem(&error), "agent host stopped answering");
                let why = format!(
                    "Farhelm couldn't tell whether the agent is still running: {}",
                    request_cause(&error)
                );
                let ended = match mode {
                    LeaveUnreadHost => Err(anyhow::Error::msg(why.clone())),
                    EndUnreadHost => {
                        self.try_end_agent_host(socket, session_id, verified, false, None)
                            .await
                    }
                };
                return EndedStart {
                    ended: confirm(ended).await,
                    child: if first.child_exit.is_some() {
                        Ok(None)
                    } else {
                        Err(why)
                    },
                };
            }
        };
        let ended = confirm(
            self.shut_down_agent_host(socket, connection)
                .await
                .map_err(anyhow::Error::msg),
        )
        .await;
        EndedStart { ended, child }
    }

    /// Ask the agent host behind `connection` (at `socket`) to shut down,
    /// and remove the socket file it leaves once it has: the end of a host
    /// whose tag the caller has already found to be the session's, over
    /// the connection that tag was read on. Delete keeps that connection
    /// from its preflight to here, so what it shuts down is the host it
    /// checked and never a replacement bound at the same path since
    /// (R-FYA95, R-BYFGV).
    ///
    /// Shutting down hangs up the child's process group
    /// (`crates/agent-host/CONTRACT.md`, R-QKWRB). A `Goodbye` or a closed
    /// connection is not the end: the host counts as ended once its process
    /// (the connection's peer) or its socket is seen gone within the end
    /// wait, and a host that refuses `Shutdown` or lingers is ended with the
    /// verified signal to that peer (R-SCC4F, R-FYA95). Only a host whose
    /// end still cannot be confirmed (its process unknown, a signal it
    /// survives) is an `Err`, and the caller keeps what it would otherwise
    /// remove.
    pub(crate) async fn shut_down_agent_host(
        &self,
        socket: &Path,
        connection: AgentConnection,
    ) -> Result<(), String> {
        // A test's stand-in for a host whose end cannot be confirmed at all
        // (`agent_host_shutdown_fault`): the host is then neither asked nor
        // signalled, so it stays running, as one that survives SIGKILL or
        // whose process cannot be verified may.
        let faulted = self
            .seams
            .faults
            .agent_host_shutdown_fault()
            .and_then(|fault| fault().err());
        if let Some(error) = faulted {
            warn!(socket = %socket.display(), %error, "unconfirmed agent shutdown");
            return Err(format!(
                "the agent process did not confirm its shutdown: {error}"
            ));
        }
        // Read before anything is sent: the process the tag was read from,
        // which the verified signal re-checks before every signal.
        let peer = connection.peer();
        let sent = connection
            .shutdown()
            .await
            .map(drop)
            .map_err(|error| error.to_string());
        match crate::hosts::stop::after_agent_shutdown(peer, sent, socket, StopLimits::default())
            .await
        {
            HostOutcome::Stopped(_) => {
                self.agent_host_found_gone(socket).await;
                Ok(())
            }
            HostOutcome::Unconfirmed(why) => {
                warn!(socket = %socket.display(), %why, "unconfirmed agent shutdown");
                Err(match peer {
                    Some(process) => unconfirmed_agent_shutdown(process.pid),
                    None => "the agent process did not confirm its shutdown and Farhelm \
                             could not identify it"
                        .into(),
                })
            }
        }
    }

    /// End the agent host at `socket`, which no longer answers usefully
    /// (`why`), with the verified signal to `process`, the session's own
    /// host as a runtime or failed create verified it or as Delete's
    /// preflight found it serving a recorded socket (R-FYA95, R-JTD92),
    /// and account for it once confirmed ended. If the signal checks
    /// (R-BY6RJ, R-B3W16) fail, `Err` names the last known process. The log
    /// keeps the signal failure, which can include the socket path.
    pub(crate) async fn signal_agent_host(
        &self,
        socket: &Path,
        process: &HostProcess,
        why: &str,
    ) -> Result<(), String> {
        match crate::hosts::stop::signal(process, socket, why, ClientDeadlines::default()).await {
            HostOutcome::Stopped(_) => {
                self.agent_host_found_gone(socket).await;
                Ok(())
            }
            HostOutcome::Unconfirmed(why) => {
                warn!(socket = %socket.display(), %why, "unconfirmed agent end");
                Err(unconfirmed_agent_shutdown(process.pid))
            }
        }
    }

    /// Whether the agent host at `socket`, whose shutdown over a kept
    /// connection was not confirmed, has since been confirmed gone: for
    /// Delete, whose preflight verified the host and whose end found the
    /// connection broken, as when the host died in between. A confirmed-gone
    /// host is accounted for ([`Self::agent_host_found_gone`]) and `true`.
    ///
    /// Gone is the client's own verdict (`ConnectError::Gone`: nothing
    /// serves the socket and no live process names it), never "did not
    /// answer" (R-ESHTV, R-HQRVS), and nothing is contacted while the
    /// socket's directory fails its check (R-9K9QQ). A host that answers is
    /// left as it is,
    /// never shut down over this new connection: it may not be the host the
    /// preflight verified (R-FYA95). Connecting takes it over, which
    /// displaces no one: no runtime holds an earlier run's socket (the
    /// preflight refused one that did) and the caller's lifecycle claim
    /// keeps the session from starting another.
    pub(crate) async fn agent_host_confirmed_gone(&self, socket: &Path) -> bool {
        if crate::hosts::check_agent_socket(socket).is_err() {
            return false;
        }
        match AgentConnection::connect_with(socket, ClientDeadlines::default()).await {
            Err(ConnectError::Gone(_)) => {
                self.agent_host_found_gone(socket).await;
                true
            }
            Ok(_) | Err(_) => false,
        }
    }

    /// Account for the agent host at `socket` being ended: its leftover
    /// socket file is removed once judged gone again
    /// ([`Supervisor::remove_ended_socket`]), and it is no longer one this
    /// supervisor's runtimes drove.
    pub(crate) async fn agent_host_found_gone(&self, socket: &Path) {
        self.remove_ended_socket(socket).await;
        self.forget_driven_agent_host(socket);
    }

    /// Commit the conversation session `entry`'s direct agent last reported
    /// over its protocol, when it differs from the committed one
    /// ([`Self::record_direct_conversation`]). The ticker calls this every
    /// tick; Restart calls it at decision time, so a Restart right after the
    /// agent opened its session does not wait for the next tick to resume it.
    /// Each refused value is tried once per runtime
    /// (`DirectAgentHandle::first_commit_attempt`), so one that is refused
    /// costs one warning, not one per tick; a Restart still resumes the
    /// runtime's own report when nothing was committed. An attempt that
    /// failed on the store is forgotten and tried again next tick: a
    /// transient store error must not leave the Restart offer "not
    /// captured" for the rest of the run, and a store that keeps failing
    /// warns on every tick anyway, for every session.
    ///
    /// A runtime whose agent advertised no way to continue a conversation
    /// reports none, so this commits nothing and leaves the capture an
    /// earlier run made as it is: such a session is not offered Restart
    /// while that run lasts (`status::continues_no_conversation`), and a
    /// Restart with a launch that can continue still resumes the capture
    /// (or, named, the conversation the user gives).
    ///
    /// An unconfirmed root likewise reports no conversation. In that
    /// case the runtime itself withdraws the old capture under this
    /// same claim before viewers can see the new root (R-K32D7).
    ///
    /// The check against what is committed, the attempt mark and the write
    /// all happen under the session's capture claim. A caller that finds a
    /// value it has to commit therefore waits for any attempt in flight
    /// before it decides, and Restart's decision-time call returns only
    /// once the value the runtime reports is in the store or settled
    /// otherwise. With the mark taken outside the claim, a tick could mark
    /// the value and then wait on the claim, and a Restart in between would
    /// find the value tried, return at once, and read the previous capture
    /// from the store. A conversation clear (`crate::direct_agent`,
    /// R-BWGME) makes that previous capture a conversation the user left,
    /// so the Restart would resume it. For the same reason the value is read
    /// again once the claim is held. A runtime catching up with its host
    /// after a reconnect does not report the stored checkpoint's
    /// conversation, which can predate the clear: it keeps reporting the core
    /// it served before until the new one has caught up, or its output waits
    /// for room (`INTERNALS.md`, R-K32D7).
    pub(crate) async fn commit_direct_conversation(&self, entry: &Arc<SessionEntry>) {
        let Some(direct) = entry.direct.as_ref() else {
            return;
        };
        let reported = || direct.status().core.and_then(|core| core.conversation);
        let Some(conversation) = reported() else {
            return;
        };
        let committed = || {
            entry
                .run
                .capture
                .lock()
                .expect("capture mutex poisoned")
                .committed_conversation()
                .map(str::to_owned)
        };
        // A supervisor that may not record yet keeps the value untried, so
        // it is committed once recording is allowed. The unclaimed check
        // only spares a tick the claim when nothing changed.
        if committed().as_deref() == Some(conversation.as_str()) || !self.may_record() {
            return;
        }
        let _capture_claim = self.claim_capture_for_report(&entry.info.id).await;
        // Delete can fail and reopen the same generation. A tick that
        // still holds the old handle must not restore its report after
        // the new runtime has withdrawn it.
        if direct.is_closed() {
            return;
        }
        // Sampled again under the claim: while this waited, a clear may have
        // moved the run on, and the value read before the wait would then
        // commit a conversation the run left.
        let Some(conversation) = reported() else {
            return;
        };
        if committed().as_deref() != Some(conversation.as_str())
            && direct.first_commit_attempt(&conversation)
        {
            let outcome = self.record_direct_conversation(entry, &conversation).await;
            // The mirror suppresses repeat writes until withdrawal. If Clear
            // is refused we must be able to record that same ID again.
            if outcome == Committed::StoreFailed
                || committed().as_deref() == Some(conversation.as_str())
            {
                direct.forget_commit_attempt();
            }
        }
    }

    /// Save a newly reported acceptance silently since nothing in the
    /// listing changes. Restart passes its lifecycle claim. The ticker
    /// tries to claim only when something changed. As with conversation
    /// capture, the sample can be obsolete by the time we own the claim.
    ///
    /// No sample leaves the stored pair alone. A failed write must
    /// reach Restart before it stops the only agent that knows the pair.
    pub(crate) async fn commit_direct_config_overrides(
        &self,
        entry: &SessionEntry,
        lifecycle: Option<&super::KeyedGuard>,
    ) -> anyhow::Result<()> {
        let Some(direct) = entry.direct.as_ref() else {
            return Ok(());
        };
        let changed = || {
            direct
                .settled_config_overrides()
                .filter(|pair| direct.committed_config_overrides().as_ref() != Some(pair))
        };
        if !self.may_record() || changed().is_none() {
            return Ok(());
        }
        let id = &entry.info.id;
        // The old agent can still take input during the settle. Don't
        // let the ticker change Restart's decision under it. If Restart
        // refuses, the next pass will pick up the switch. Tab attaches
        // can have to retry while the claim is held, so check for a
        // changed pair before taking it.
        let _ticker_claim = if lifecycle.is_none() {
            let Some(claim) = self.lifecycle_locks.try_claim(id) else {
                return Ok(());
            };
            Some(claim)
        } else {
            None
        };
        let _capture_claim = self.claim_capture_for_report(id).await;
        let Some(pair) = changed() else {
            return Ok(());
        };
        self.store
            .record_direct_config_overrides(id, entry.generation, &pair)
            .await?;
        *direct.committed_config_overrides() = Some(pair);
        Ok(())
    }

    /// Read the row independently of the runtime and its commit cache.
    /// Listings deliberately expose only launch settings, so they cannot
    /// tell a test what a plain Restart after a reboot would use.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn saved_direct_config_for_test(
        &self,
        id: &str,
    ) -> Option<crate::store::DirectConfigOverrides> {
        let json: Option<String> = rusqlite::Connection::open(self.state_dir.join("supervisor.db"))
            .expect("open supervisor.db")
            .query_row(
                "SELECT direct_config_overrides FROM sessions WHERE id = ?1",
                [id],
                |row| row.get(0),
            )
            .expect("the session exists");
        json.map(|value| serde_json::from_str(&value).expect("stored model and effort"))
    }

    /// Commit `conversation`, the identity session `entry`'s direct agent
    /// reported over its protocol, as the session's captured conversation:
    /// what Restart resumes (R-H4XZZ). The same generation-fenced write and
    /// in-memory mirror an accepted hook report gets; the caller holds the
    /// session's capture claim ([`Self::commit_direct_conversation`]). A
    /// value the kind does not accept is dropped with a warning. Says
    /// whether the attempt ended on a store error, which is worth trying
    /// again, or anything else, which is not.
    async fn record_direct_conversation(
        &self,
        entry: &Arc<SessionEntry>,
        conversation: &str,
    ) -> Committed {
        let id = &entry.info.id;
        if !self.may_record() {
            return Committed::Settled;
        }
        if !crate::agent_kind::accepts_reported_conversation(entry.snapshot.kind, conversation) {
            warn!(session = %id, bytes = conversation.len(),
                "the agent reported a conversation identity Farhelm does not accept; not recording it");
            return Committed::Settled;
        }
        let row = match self.store.session(id).await {
            Ok(Some(row)) if row.generation == entry.generation => row,
            Ok(_) => return Committed::Settled,
            Err(error) => {
                warn!(session = %id, error = %format!("{error:#}"),
                    "could not read the session to record its agent's conversation");
                return Committed::StoreFailed;
            }
        };
        let written = self
            .store
            .record_reported_conversation(id, entry.generation, conversation)
            .await;
        let outcome = if written.is_err() {
            Committed::StoreFailed
        } else {
            Committed::Settled
        };
        if let Err(error) = self.finish_reported_admission(
            id,
            written,
            conversation,
            "protocol",
            entry.generation,
            Some(Arc::clone(entry)),
            row.capture_ownership_version,
        ) {
            warn!(session = %id, error = %error.message,
                "could not record the conversation the agent reported");
        }
        outcome
    }

    // ---- Restart -----------------------------------------------------------------

    /// Restart session `entry`'s directly integrated agent (R-TK73X): stop the
    /// old agent's process tree, open a new launch generation, start a fresh
    /// agent host (R-VYRDE) whose initial checkpoint carries the old transcript
    /// above a restart separator and the conversation to continue, publish it,
    /// and end the old host. The agent's protocol then resumes the conversation
    /// (`session/resume`, keeping the carried transcript, or `session/load`,
    /// replacing it with the agent's own replay), as the driver decides from
    /// what the agent advertises. When the agent cannot continue it, or opens
    /// another one, the new run ends as a failed start, keeping the carried
    /// transcript, with an error saying Restart never switches to another
    /// conversation (`DirectStart::restart`; R-75ND8, R-A6JEC): the Restart
    /// itself has succeeded by then, and the capture is left as it was. A
    /// resume or load that failed may pass on another try, so Restart stays
    /// offered; while the run's agent is known to advertise neither, no try of
    /// the same launch can pass, so Restart is not offered
    /// (`status::continues_no_conversation`) and the caller refuses every
    /// Restart of that launch, named ones included, before reaching here
    /// ([`continues_none_refusal`]); a Restart with another launch resumes the
    /// kept capture, or the conversation it names.
    ///
    /// Plain Restart uses any model and effort saved before settling the
    /// old hosts. Submitting Restart with clears those choices even if the
    /// launch is unchanged. A definitive abort restores them with the run.
    ///
    /// `restart_with` may replace the launch with another direct agent
    /// launch; a switch between a direct agent and a terminal agent is
    /// refused, since the two run in different hosts and resume in
    /// different ways. The conversation is the one `named` gives, for a
    /// Restart with a conversation the user chose (R-RG0ME: it need not be
    /// the captured one, and needs no capture at all); otherwise the
    /// captured one, or the runtime's own when its capture has not been
    /// committed yet. An unnamed Restart must also account for a run
    /// whose host went away before the capture caught up (R-BQ832).
    /// That run's last report can explain a refusal. It can't supply a
    /// target in place of a missing capture. A named start's
    /// argv is the launch's own start command (`validate_named_start`
    /// requires it), so the agent runs that either way; the conversation
    /// reaches it only over its protocol.
    ///
    /// The caller holds the lifecycle claim throughout. Check the live run
    /// before settling other hosts, then check any recovered run before
    /// probing the conversation (R-BQ832). The viewer stays attached until
    /// [`Self::close_chat`] accepts the final stop check. Copy the closed
    /// run's history before [`Self::stop_closed_chat`] sweeps the agent.
    /// Shell tabs stay open throughout. On failure after close and before
    /// the generation claim, reopen the previous runtime for viewing, even if
    /// the agent has stopped (R-BQ832), unless the supervisor is stopping
    /// (R-4TAK1). In particular, a Codex goal can change right up to exit and
    /// prevent the new launch (R-BB0YW).
    ///
    /// The reply describes the published entry as a listing would, read once
    /// the old host was dealt with: its open shell tabs, the new run's status,
    /// the session's activity and notifications, and whether the new agent
    /// host is still there. A failure to describe the session's checkout
    /// after that says the Restart succeeded, as a terminal Restart's does
    /// (`Supervisor::restart_reply`).
    ///
    /// The captured conversation is kept, as a terminal agent's is when its
    /// harness always reports a named start's conversation
    /// (`NamedConversationCapture::Always`): the new runtime reports the
    /// conversation its protocol opened, which replaces it.
    ///
    /// A start that fails definitively after the generation was claimed (no
    /// new host can remain and the sweep confirmed the failed launch's
    /// processes gone) restores the previous run
    /// (`SessionStore::abort_relaunch`) and puts the old host back on the
    /// session map with a fresh runtime, under the claimed generation
    /// ([`Self::reopen_previous_runtime`]), so its transcript
    /// stays viewable. If the store refuses to restore it, the replacement
    /// stays as launching, read through the previous host, and the error says
    /// so too (R-BQ832). Any other failed start keeps the replacement under
    /// the claimed generation as launching (R-C0AHZ), read through the new
    /// host if one may remain, and its error says what could not be
    /// confirmed.
    ///
    /// A confirmation the store refuses once the new host runs restores
    /// nothing: the new run stays published as launching, the old host is
    /// still ended, and the Restart replies with that error (R-0GZCQ), as a
    /// terminal Restart does.
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn restart_direct_session(
        &self,
        bulk: bool,
        goal_consent: Option<farhelm_proto::ResumeGoalConsent>,
        entry: &Arc<SessionEntry>,
        snapshot: &super::SessionSnapshot,
        stop_if_running: bool,
        restart_with: Option<farhelm_proto::SessionLaunch>,
        named: Option<farhelm_proto::NamedConversationStart>,
        extra_instructions: Option<String>,
    ) -> anyhow::Result<farhelm_proto::SessionInfo> {
        use super::{ErrorKind, RequestError};
        let id = entry.info.id.clone();
        let launch = restart_with.as_ref().unwrap_or(&entry.info.launch);
        if !runs_direct(entry.snapshot.kind) || !runs_direct(launch.agent_kind()) {
            return Err(RequestError::new(
                ErrorKind::Conflict,
                "Restart can't switch between a chat in Farhelm and an agent in a terminal. \
                 Start a new session instead.",
            )
            .into());
        }
        let credentials = self.direct_credentials(launch.agent_kind()).await?;
        launch
            .require_start_supported()
            .map_err(|reason| RequestError::new(ErrorKind::Conflict, reason))?;
        let old = entry.direct.clone();
        let old_status = old.as_ref().map(DirectAgentHandle::status);
        let named_given = named.is_some();
        // The stored capture and the runtime's report are each read back
        // through the kind's own check for that form (R-V4QDG): a value this
        // build cannot use (a reserved locator, a malformed id) is treated as
        // no conversation, never handed to the agent to resume.
        let kind = entry.snapshot.kind;
        let claude = crate::direct_agent::needs_claude_adapter(kind);
        if claude && (named.is_some() || snapshot.canonical_cwd.is_none()) {
            return Err(RequestError::new(
                ErrorKind::Conflict,
                "Claude (Farhelm) can only resume this session's conversation in its original folder.",
            ).into());
        }
        let conversation = named
            .map(|named| named.conversation)
            .or_else(|| {
                snapshot
                    .captured_conversation
                    .clone()
                    .filter(|value| crate::agent_kind::accepts_stored_conversation(kind, value))
            })
            .or_else(|| {
                old_status
                    .as_ref()
                    .and_then(|status| status.core.as_ref())
                    .and_then(|core| core.conversation.clone())
                    .filter(|value| crate::agent_kind::accepts_reported_conversation(kind, value))
            });
        let Some(conversation) = conversation else {
            // Even a stale Resume offer can leave us with no usable ID.
            // Give it the same explanation as an unavailable offer.
            let reason = farhelm_proto::RestartOffer::NotCaptured
                .unavailable_reason(
                    kind,
                    launch.launch_kind(),
                    launch.is_shell(),
                    launch.is_undeclared_command(),
                    false,
                    &snapshot.persistent_hook_setup,
                )
                .expect("NotCaptured always has a reason");
            return Err(RequestError::new(ErrorKind::Conflict, format!("{reason}.")).into());
        };
        let was_running = check_chat_stop(
            old_status
                .as_ref()
                .zip(old.as_ref().map(DirectAgentHandle::socket)),
            stop_if_running,
        )?;
        self.check_restart_scope(&id, entry.generation).await?;
        super::ensure_cwd_usable(&entry.info.cwd).await?;
        let launch_cwd =
            super::ensure_cwd_identity(&entry.info.cwd, snapshot.canonical_cwd.as_deref())
                .await?
                .unwrap_or_else(|| entry.info.cwd.clone());
        let argv = launch
            .start_argv()
            .map_err(|message| RequestError::new(ErrorKind::InvalidRequest, message))?;
        let session_token = self
            .store
            .session_token(&id)
            .await
            .context("reading this session's spawn credential for a relaunch")?
            .context("the session vanished before its spawn credential could be read")?;
        // Decision time: what the run carries, checked against the
        // conversation the Restart resumes before anything is touched
        // (`restart_carry`). This matching belongs to the decision, not to
        // the last check below: a clear that finishes while the settle runs
        // leaves the Restart resuming the conversation it decided on, the
        // brief window R-BPTZ2 accepts, with this transcript, which is that
        // conversation's. The transcript is read again once the runtime is
        // closed, so the new host carries what the run said up to the close;
        // this one stands in when that later read is of another
        // conversation.
        let harness = entry.info.launch.agent_type().ok_or_else(|| {
            RequestError::new(
                ErrorKind::Conflict,
                "Restart needs the session's original agent type.",
            )
        })?;
        let decided = restart_carry(
            old.as_ref()
                .map(DirectAgentHandle::restart_decision)
                .or_else(|| {
                    entry
                        .run
                        .previous_prompts
                        .as_ref()
                        .map(|old| old.run.clone())
                }),
            named_given,
            &conversation,
            harness,
            RunSource::Live,
        )?;
        // Look after taking the transcript so a host lost during the
        // preceding awaits can't slip between the checks. A gone host
        // leaves no transcript, but even a runtime that never finished
        // catching up can remember a more recent conversation (R-05KGH).
        // Never use that memory to choose the target.
        let reading = old.as_ref().map(DirectAgentHandle::reading);
        let mut gone_mismatch = super::super::status::gone_conversation(entry, reading.as_ref())
            .filter(|current| {
                !named_given && decided.conversation.is_none() && *current != conversation
            })
            .map(|current| mismatch_refusal(current, &conversation, harness, RunSource::Gone));
        if reading
            .as_ref()
            .is_some_and(|reading| reading.conversation.is_some())
            && let Some(refusal) = gone_mismatch.take()
        {
            return Err(refusal.into());
        }
        // A witnessed exit can let the stop check pass during a
        // reconnect. Don't bypass the previous choice or name it while
        // the runtime could still be catching up (R-K32D7).
        if gone_mismatch.is_some()
            && let Some((runtime, reading)) = old.as_ref().zip(reading.as_ref())
            && !super::super::status::can_name_gone_conversation(&reading.status)
        {
            return Err(RequestError::new(
                ErrorKind::Conflict,
                retrying_host_refusal(runtime.socket(), "this session's", "nothing was restarted"),
            )
            .into());
        }

        let earlier = self.settle_chat_hosts(entry, None).await?;
        let mut recovered_running = false;
        let (mut earlier, recovered) = self
            .recover_chat(
                entry,
                earlier,
                RefusedAction::Restart,
                |reading, socket, _, _| {
                    if !restart_may_close(reading, stop_if_running) {
                        return Err(restart_close_refusal(reading, socket, stop_if_running).into());
                    }
                    recovered_running = reading.status.agent_running() == Some(true);
                    Ok(())
                },
            )
            .await?;
        // Even a clear the recovered host hasn't checkpointed owns
        // that transcript. Compare it only once stop consent is settled.
        let decided = match recovered {
            Some(run) => restart_carry(
                Some(run),
                named_given,
                &conversation,
                harness,
                RunSource::EarlierLaunch,
            )?,
            None => decided,
        };

        // An ambiguous failure can leave the session without a runtime.
        // Give any surviving host's transcript the first say. If neither
        // it nor this launch named a conversation, the failed attempt
        // changed nothing about the last choice the user still faces.
        if decided.conversation.is_none()
            && let Some(refusal) = gone_mismatch
        {
            return Err(refusal.into());
        }

        // Check the recovered agent's work before probing the saved
        // conversation. A failed lookup mustn't hide a working chat that
        // needs to reconnect for stop consent. A live runtime still gets
        // the final check under its input lock after the probe.
        let (argv, installation) = if claude {
            let selection = launch.agent_selection().ok_or_else(|| {
                RequestError::new(
                    ErrorKind::Conflict,
                    "Missing Claude (Farhelm) launch settings.",
                )
            })?;
            let mut plan = direct_plan(launch_cwd.clone(), Some(selection));
            plan.restart = true;
            plan.conversation = Some(conversation.clone());
            let (argv, installation) = self
                .prepare_claude(
                    &plan,
                    selection.workspace_trust,
                    selection.wrapper_prefix.as_deref(),
                    argv,
                    tokio::time::Instant::now() + Duration::from_secs(8),
                )
                .await
                .map_err(|reason| RequestError::new(ErrorKind::Conflict, reason))?;
            (argv, Some(installation))
        } else {
            (argv, None)
        };

        // Inspect while the old agent can still be left running. Keep the
        // claim across the stop and publication of the new runtime.
        let resume = super::resume_goal::Resume {
            replacing: Some((&id, &entry.info.launch)),
            named: named_given,
            launch,
            thread_id: &conversation,
            cwd: &launch_cwd,
            bulk,
            consent: goal_consent.as_ref(),
        };
        let resume_claim = self.claim_resume(&resume).await?;

        self.close_chat(
            entry,
            |reading| {
                restart_may_close(reading, stop_if_running)
                    && (!claude || claude_can_resume_at_close(reading, &conversation))
            },
            |reading, socket| restart_close_refusal(reading, socket, stop_if_running).into(),
        )
        .await?;

        // The transcript and any interrupted load can fall back to the
        // decision. A host read without a runtime already includes the
        // closed run's missing prompts. No one could take new input there.
        let carried = match &old {
            Some(old) if earlier.carried.is_none() => {
                carry_at_close(old.carried_run(), decided, named_given, &conversation)
            }
            Some(_) | None => decided,
        };
        let root = self.closed_chat_root(entry, RefusedAction::Restart).await?;
        // The recovered chat can be the one we asked to stop. Other
        // launches count for the goal check alone and may be leftovers.
        let stopped_agent = root.is_some() || recovered_running;
        let may_have_run = was_running || root.is_some() || !earlier.roots.is_empty();
        self.stop_closed_chat(entry, &mut earlier, root, false, RefusedAction::Restart)
            .await
            .map_err(|failure| match failure {
                ChatStopFailure::Sweep(error) | ChatStopFailure::AfterSweep(error) => error,
            })?;

        // `check_restart_scope` has found a usable manager, so this does not
        // fail; if it did, the session would keep its previous run.
        let scoped = match self.scope_selected(&id).await {
            Ok(scoped) => scoped,
            Err(refusal) => {
                self.reopen_previous_runtime(entry, None).await;
                return Err(relaunch::before_start_failed(refusal.into(), stopped_agent));
            }
        };
        // The old agent could change the goal right up to its exit. Refuse
        // to start a replacement on consent for the previous goal.
        if may_have_run
            && resume_claim.is_some()
            && let Err(error) = self.verify_resume(&resume).await
        {
            self.reopen_previous_runtime(entry, None).await;
            return Err(error.context(if stopped_agent {
                "The old agent was stopped. Farhelm could not resume the conversation"
            } else {
                "The previous run ended, but Farhelm could not resume the conversation"
            }));
        }

        let opening = Opening {
            stopped_agent,
            retire_profiles: earlier.retire_profiles,
            basis: crate::store::OfferBasis {
                captured_conversation: snapshot.captured_conversation.clone(),
                capture_ownership_version: snapshot.capture_ownership_version,
            },
            scoped,
            clear_capture: false,
            kind: crate::store::TerminalKind::AgentHost,
            // Even submitting the identical launch clears the saved choices.
            replacement: restart_with.as_ref(),
            highest: earlier.highest,
            kept_later: earlier
                .carried
                .as_ref()
                .is_some_and(|host| host.generation > entry.generation),
            fresh_start: None,
        };
        let old = OldChat {
            entry,
            launch,
            replaced_launch: restart_with.is_some(),
            restore_unknown: false,
            earlier,
        };
        let new = NewChat {
            entry,
            launch,
            fresh: None,
        };
        let input = DirectInput {
            session_token,
            argv,
            launch_cwd,
            credentials,
            phase: crate::agent_kind::LaunchPhase::Start,
            start: DirectStart {
                installation,
                config_overrides: None,
                conversation: Some(conversation),
                synthetic_prompt: false,
                initial_prompt: None,
                extra_instructions,
                carried,
                restart: true,
            },
        };
        // Keep resume_claim in this frame through publication. Another
        // session must not claim the same thread while the runtime changes.
        relaunch::restart(self, entry, opening, old, new, input).await
    }

    /// Stop the old chat without asking whether it can be resumed. Keep
    /// its host and record for undo. The new agent may inherit only the
    /// undelivered list, and only if it too is a chat.
    pub(super) async fn stop_chat_for_replace<'a>(
        &self,
        entry: &'a Arc<SessionEntry>,
        request: &ReplaceRequest,
        prepared: &super::replace::Prepared,
        lifecycle: &super::KeyedGuard,
        files: &crate::service::session_hosts::LaunchFiles,
    ) -> Result<super::replace::Stopped<OldChat<'a>>, relaunch::ReplaceFailure> {
        use relaunch::ReplaceFailure;
        let earlier = self
            .settle_chat_hosts(entry, Some((request, files)))
            .await?;
        self.recheck_bulk_replace(entry, request).await?;
        let (mut earlier, recovered) = self
            .recover_chat(
                entry,
                earlier,
                RefusedAction::Replace,
                |reading, _, run, generation| {
                    // Neither bulk check could see this detached run. A
                    // resumable capture would already have refused, so
                    // any usable ID recovered here needs protecting.
                    if request.source == super::replace::Source::Bulk {
                        super::check_bulk_conversation(entry, run.conversation.as_deref(), None)?;
                        super::check_bulk_chat_status(&reading.status)?;
                    }
                    // A settled host can be the only surviving copy of an
                    // earlier chat. Its activity says nothing about the run
                    // whose stop the user approved.
                    if generation != entry.generation
                        || (entry.direct.is_none()
                            && crate::service::status::agent_info_with_direct(entry, None)
                                .agent_known_ended())
                    {
                        return Ok(());
                    }
                    check_chat_replacement(ChatFailure::of(entry), request, reading)
                },
            )
            .await?;
        if entry.direct.is_none()
            && earlier.carried.is_none()
            && earlier.spares.is_none()
            && super::replace::unknown_agent(entry)
        {
            // No host accounted for this run, and no spare has already
            // made us check the scopes with no record left.
            return Err(ReplaceFailure::Refused(NeedsCleanup::LostRuntime.into()));
        }

        let checked = async {
            if entry.direct.is_none() {
                request.check_consent(entry, false, false)?;
            }
            self.recheck_replace_goal(request, prepared).await
        }
        .await;
        if let Err(refusal) = checked {
            // Even an idle chat needs reconnecting if another launch
            // or a change to the requested conversation vetoes the stop.
            if recovered.is_some()
                && let Some(host) = earlier.carried.take()
            {
                drop(earlier);
                self.reconnect_working_chat(entry, host).await;
            }
            return Err(refusal.into());
        }
        let failure = ChatFailure::of(entry);
        self.close_chat(
            entry,
            |reading| check_chat_replacement(failure, request, reading).is_ok(),
            |reading, _| {
                check_chat_replacement(failure, request, reading)
                    .expect_err("the same reading refused the close")
            },
        )
        .await?;

        // The old host is the only place a later Restart could recover
        // this run after undo, even if Replace itself needs no history.
        if recovered.is_some()
            && let Some(host) = &mut earlier.carried
        {
            host.keep_until_publish = true;
        }
        let (conversation, carry) = replacement_chat_state(entry, recovered);
        // Even a readable history can't establish who owned a conflicting
        // launch. Remember that uncertainty after its record is gone.
        let restore_unknown = entry.run.recovery.unreadable()
            || (entry.direct.is_none() && super::replace::unknown_agent(entry))
            || earlier.spares.as_ref().is_some_and(|hosts| {
                hosts
                    .generations
                    .iter()
                    .any(|&generation| generation >= entry.generation)
            });
        let root = self.closed_chat_root(entry, RefusedAction::Replace).await?;
        self.stop_closed_chat(
            entry,
            &mut earlier,
            root,
            restore_unknown,
            RefusedAction::Replace,
        )
        .await
        .map_err(|failure| match failure {
            ChatStopFailure::Sweep(error) => ReplaceFailure::StopUnclear(error),
            ChatStopFailure::AfterSweep(error) => ReplaceFailure::stopped(error),
        })?;

        // A model change could have completed during settlement. Only
        // the old run's undo can use it. The conversation seen above is
        // for the notice alone and must never become a capture here.
        let stopped = super::replace::Stopped {
            highest: earlier.highest,
            kept_later: earlier
                .carried
                .as_ref()
                .is_some_and(|host| host.generation > entry.generation),
            old: OldChat {
                entry,
                launch: &entry.info.launch,
                replaced_launch: false,
                restore_unknown,
                earlier,
            },
            conversation,
            carry,
        };
        if let Err(error) = self
            .commit_direct_config_overrides(entry, Some(lifecycle))
            .await
        {
            stopped.old.refused(self).await;
            return Err(ReplaceFailure::stopped(error.context(
                "The old agent stopped, but Farhelm couldn't save its model and effort.",
            )));
        }
        Ok(stopped)
    }

    /// Fence the session's other agent starts and pin their children
    /// while the chat still accepts input (R-RZ3CE). Never take over the
    /// runtime's own connection (R-K6QFQ). A refusal may have fenced
    /// starters, but leaves hosts, records and the viewer in place.
    async fn settle_chat_hosts(
        &self,
        entry: &SessionEntry,
        replace: Option<(&ReplaceRequest, &crate::service::session_hosts::LaunchFiles)>,
    ) -> anyhow::Result<EarlierLaunches> {
        let id = &entry.info.id;
        self.settle_earlier_agent_hosts(
            id,
            entry.generation,
            entry.agent_instance.as_deref(),
            entry.direct.as_ref().map(DirectAgentHandle::socket),
            replace.map(|(request, files)| (request, files, entry)),
        )
        .await
        .map_err(|error| {
            if replace.is_some() {
                error
            } else {
                chat_settlement_refusal(entry, error)
            }
        })
    }

    /// Recover a run that no runtime caught up with, or refuse if its
    /// transcript can't be read (R-KZ016). Check work before the caller
    /// compares conversations. A working agent may have switched since a
    /// backup, and the user needs to see that run to decide whether to
    /// stop it. On a failed stop check release the other connections
    /// before trying to reconnect it. Otherwise keep the pins through the sweep.
    /// There is no live input here, so this one reading stands (R-BB0YW).
    /// Give the check the recovered conversation too, so a bulk refusal
    /// can reconnect the host just as a refusal to stop work does.
    async fn recover_chat(
        &self,
        entry: &SessionEntry,
        mut earlier: EarlierLaunches,
        action: RefusedAction,
        check: impl FnOnce(&ClosingReading, &Path, &CarriedRun, i64) -> anyhow::Result<()>,
    ) -> anyhow::Result<(EarlierLaunches, Option<CarriedRun>)> {
        let Some((run, reading)) = self
            .read_newest_settled_host(entry, entry.direct.as_ref(), &mut earlier, action)
            .await?
        else {
            return Ok((earlier, None));
        };
        let host = earlier
            .carried
            .take()
            .expect("a successful read kept its host");
        if let Err(refusal) = check(&reading, &host.socket, &run, host.generation) {
            drop(earlier);
            self.reconnect_working_chat(entry, host).await;
            return Err(refusal);
        }
        earlier.carried = Some(host);
        Ok((earlier, Some(run)))
    }

    /// Recheck liveness and work under the runtime's input lock. A
    /// prompt accepted while settling hosts can start work after the
    /// first check (R-BB0YW). The caller applies all of its checks to
    /// that same reading. A refusal leaves input and the viewer alone.
    /// Both the attachments lock and the runtime's state lock are held
    /// while `allow` runs. Decide quickly from the supplied reading and
    /// values already in hand, without taking locks or doing I/O. Only
    /// `refusal` can consult the filesystem after releasing both locks.
    ///
    /// Take the viewer under the attachments lock that spans the close
    /// so the closing stream's own detach can't beat "session restarted"
    /// (R-J75PP). After this the viewer must reattach even on failure.
    /// Closing before the sweep keeps the observer from reporting the
    /// stop as the session's exit. Without a settled outcome the closed
    /// runtime reads Unknown (R-N0Z5E).
    pub(super) async fn close_chat(
        &self,
        entry: &SessionEntry,
        allow: impl FnOnce(&ClosingReading) -> bool,
        refusal: impl FnOnce(&ClosingReading, &Path) -> anyhow::Error,
    ) -> anyhow::Result<()> {
        let id = &entry.info.id;
        let viewer = {
            let mut attachments = self.attachments.lock().await;
            if let Some(old) = &entry.direct
                && let Err(reading) = old.close_if(allow)
            {
                drop(attachments);
                return Err(refusal(&reading, old.socket()));
            }
            Self::take_restart_viewer(&mut attachments, id)
        };
        Self::tell_restart_viewer(id, viewer).await;
        Ok(())
    }

    /// Check the pin after closing input but before the sweep. A failure
    /// here is still a refusal. No process has been signalled, and the
    /// old runtime can reopen on the same host.
    async fn closed_chat_root(
        &self,
        entry: &SessionEntry,
        action: RefusedAction,
    ) -> anyhow::Result<Option<ProcessRoot>> {
        let verb = action.verb();
        // An adoption already in flight can still write a pin after
        // close. Under R-FNSZQ a later pin can only name the same
        // child or show it reaped. Missing the first pin would leave
        // the sweep without its root.
        // Both relaunches must keep refusing a runtime before first adoption unless the agent
        // is known to have exited.
        // Even without a runtime, a failed create can leave its
        // child's pin on the entry.
        let running = match &entry.direct {
            Some(old) => old.pinned_child_root(),
            None => entry.run.leftover_child_root(),
        };
        match running {
            Ok(root) => Ok(root),
            Err(why) => {
                self.reopen_previous_runtime(entry, None).await;
                if entry.direct.is_none() {
                    // A kept failed session: there may never have been an
                    // agent host to speak of.
                    return Err(anyhow::anyhow!(
                        "Nothing was {verb}. Farhelm {why}. Try again."
                    ));
                }
                Err(anyhow::anyhow!(
                    "Nothing was {verb}. Farhelm couldn't check whether the agent is still \
                     running ({why}), so it can't confirm that all the agent's processes stopped. \
                     Try again."
                ))
            }
        }
    }

    /// Sweep the closed chat's processes before ending any spare host
    /// (R-KQHJK, R-BQ832). Keep the host supplying history until publication
    /// and leave the highest launch number for the generation claim.
    ///
    /// On failure reopen the previous runtime, if there was one (R-BQ832),
    /// unless the supervisor is stopping (R-4TAK1) or the socket can
    /// no longer be verified after close. An unconfirmed sweep
    /// leaves the settled hosts for another attempt.
    /// A host that won't end after the sweep keeps its record too, but
    /// by then the agent's processes have stopped. Delete would try the
    /// same shutdown, so don't suggest it as a remedy.
    async fn stop_closed_chat(
        &self,
        entry: &SessionEntry,
        earlier: &mut EarlierLaunches,
        running: Option<ProcessRoot>,
        restore_unknown: bool,
        action: RefusedAction,
    ) -> Result<(), ChatStopFailure> {
        use super::{ErrorKind, RequestError};
        let verb = action.verb();
        if let Err(error) = self
            .sweep_before_direct_restart(entry, earlier, running)
            .await
        {
            self.reopen_previous_runtime(entry, None).await;
            return Err(ChatStopFailure::Sweep(anyhow::Error::msg(
                super::cleanup_failure(
                    &error,
                    if action == RefusedAction::Restart {
                        super::CleanupAction::Restart
                    } else {
                        super::CleanupAction::Stop
                    },
                ),
            )));
        }
        // The closed runtime can't report who stopped its agent. Record
        // that now, while a refusal can still leave this row in place.
        // Undo then inherits the stop. A recovered host's child can
        // belong to a different launch, and Replace must leave an
        // unreadable run unknown.
        if running.is_some() && !restore_unknown {
            let id = &entry.info.id;
            let stop = crate::store::Transition::StopCompleted {
                stopped_before_start: super::stopped_before_start(
                    &self.state_dir,
                    id,
                    entry.generation,
                )
                .await,
                exit_code: entry.exit_code(),
            };
            if let Err(error) = self.record(id, entry, stop).await {
                warn!(session = %id, error = %format!("{error:#}"), "could not record the chat agent's stop");
            }
        }
        // Replace settled a lost launch alongside a readable chat. The
        // runtime vouched for its connection, but a different host can
        // now answer at its socket. Check after close, before retiring
        // the spare records or claiming the new launch (R-FYA95). Keep
        // the chat host itself for undo (R-RZ3CE).
        if earlier.spares.is_some()
            && let Some(old) = &entry.direct
        {
            // Leave the runtime closed on failure. Reopening it on a
            // foreign socket could make it refuse that host permanently,
            // even after the original socket comes back for a retry.
            self.check_kept_chat_host(entry, old).await.context(
                "The old agent stopped. Farhelm couldn't verify its host. Nothing was replaced. Try again.",
            ).map_err(ChatStopFailure::AfterSweep)?;
        }
        let result = match earlier.discard_unreadable {
            Some(source) => {
                self.end_earlier_hosts(
                    &entry.info.id,
                    earlier,
                    Some((entry, source != super::replace::Source::Agent)),
                )
                .await
            }
            None => self.end_earlier_agent_hosts(&entry.info.id, earlier).await,
        };
        let result = match (result, earlier.spares.take()) {
            (Ok(()), Some(spares)) => spares.end(self, entry).await,
            (result, _) => result,
        };
        if let Err(error) = result {
            self.reopen_previous_runtime(entry, None).await;
            let whose = settled_process(entry);
            return Err(ChatStopFailure::AfterSweep(
                RequestError::new(
                    ErrorKind::Conflict,
                    format!(
                        "Farhelm stopped the agent's processes but couldn't confirm that {whose} \
                         recorded for this session ended ({error:#}). Nothing was {verb}. Try again."
                    ),
                )
                .into(),
            ));
        }
        Ok(())
    }

    /// A kept host can be older than the row after an undo. Match the
    /// agent and the adopted process where available. A gone host leaves
    /// no peer to check and no history to reopen.
    async fn check_kept_chat_host(
        &self,
        entry: &SessionEntry,
        old: &DirectAgentHandle,
    ) -> anyhow::Result<()> {
        let Some((connection, info)) = self
            .session_agent_host(old.socket(), &entry.info.id)
            .await?
        else {
            return Ok(());
        };
        let tag = HostTag::decode(&info.tag).map_err(|error| anyhow::anyhow!("{error}"))?;
        anyhow::ensure!(
            tag.role.is_agent_instance(entry.agent_instance.as_deref())
                && old
                    .adopted_process()
                    .zip(connection.peer())
                    .is_none_or(|(old, now)| old == now),
            "Another process answered in place of the old agent's host."
        );
        Ok(())
    }
}

/// A recovered host has already merged the prompts its last checkpoint
/// missed. A failed start can also leave only a copy in memory, with no
/// runtime at all. Take the queue only after closing input.
pub(super) fn replacement_chat_state(
    entry: &SessionEntry,
    recovered: Option<CarriedRun>,
) -> (Option<String>, crate::direct_agent::runtime::Recovery) {
    let mut run = recovered
        .or_else(|| entry.direct.as_ref().map(DirectAgentHandle::carried_run))
        .or_else(|| {
            entry
                .run
                .previous_prompts
                .as_ref()
                .map(|old| old.run.clone())
        })
        .unwrap_or_default();
    let conversation = run.conversation.take().or_else(|| {
        if run.unconfirmed {
            return None;
        }
        let reading = entry.direct.as_ref().map(DirectAgentHandle::reading);
        super::super::status::gone_conversation(entry, reading.as_ref()).map(str::to_owned)
    });
    (conversation, run.undelivered_only())
}

/// Take the launch's part of the listing before closing input. The
/// close holds the runtime lock and must decide from the closing
/// reading alone whether the chat itself failed and which run it was.
#[derive(Clone, Copy)]
pub(super) enum ChatFailure {
    Withheld,
    Launch,
    Runtime { user_ended: bool },
}

impl ChatFailure {
    /// A launch error can outlive the runtime, including an error
    /// cached while its write to the store is pending. Ask the listing
    /// what it would show without a runtime to report its own failure.
    pub(super) fn of(entry: &SessionEntry) -> Self {
        if entry.run.recovery.unreadable() {
            Self::Withheld
        } else if crate::service::status::agent_info_with_direct(entry, None)
            .failed_run()
            .is_some()
        {
            Self::Launch
        } else {
            Self::Runtime {
                user_ended: stopped_by_user(&entry.run.outcome.lock().unwrap()),
            }
        }
    }

    /// The protocol can see a Stop during startup as a failure to open.
    /// Suppress that report just as the listing does (R-BDDCN).
    fn run(self, status: &DirectStatus) -> Option<FailedRun> {
        let failed = match self {
            Self::Withheld => false,
            Self::Launch => true,
            Self::Runtime { user_ended } => status.core.as_ref().is_some_and(|core| {
                core.error.is_some() && !(user_ended && core.ended_before_opening)
            }),
        };
        failed.then(|| status.run_id().unwrap_or(FailedRun::Unknown))
    }
}

/// Even a lost agent has to match the same failed run and
/// respect ownership refusals. The runtime can learn either during
/// settlement, so repeat the check in the same lock as the close.
pub(super) fn check_lost_chat(
    failure: ChatFailure,
    request: &ReplaceRequest,
    status: &DirectStatus,
) -> anyhow::Result<()> {
    request.check_failure(failure.run(status))?;
    let Some(stopped) = status.stopped_for_good() else {
        if let Some(running) = status.agent_running() {
            request.consent.check(
                running,
                status
                    .session_status()
                    .reports_work(status.has_background_work()),
            )?;
        }
        return Ok(());
    };
    // The held socket isn't contacted again until after the sweep.
    // Delete owns tabs too, and only the app may resolve a conflict
    // with another agent at or above the approved launch.
    if stopped == Stopped::Tab {
        anyhow::bail!(stopped.cause());
    }
    if !stopped.delete_ends_host() {
        anyhow::bail!(stopped_direct_refusal(
            status.run_id().is_none(),
            stopped,
            RefusedAction::Replace
        ));
    }
    if let Stopped::OtherAgent { generation } = stopped
        && generation >= request.expected_generation
    {
        if request.source == Source::Agent {
            return Err(super::host_restart::other_agent_replace_refusal());
        }
        anyhow::ensure!(request.allow_unknown, NeedsUnknownConsent);
    }
    Ok(())
}

/// Use the reading that excludes new input. Asking the session for its
/// failed run here would try to lock the same runtime again. The run ID
/// survives an exit, even when the agent failed while still running.
fn check_chat_replacement(
    failure: ChatFailure,
    request: &ReplaceRequest,
    reading: &ClosingReading,
) -> anyhow::Result<()> {
    let status = &reading.status;
    request.check_failure(failure.run(status))?;
    if let Some(stopped) = status.stopped_for_good() {
        anyhow::bail!(stopped_direct_refusal(
            status.run_id().is_none(),
            stopped,
            RefusedAction::Replace
        ));
    }
    let running = status.agent_running().context(
        "Farhelm can't tell whether the agent is still running. Check the session and try again.",
    )?;
    request.consent.check(
        running,
        status
            .session_status()
            .reports_work(status.has_background_work()),
    )
}

/// Both Restarts can find a chat record. Keep specific refusals intact,
/// and name Delete only when it could end a host Restart has to spare.
pub(super) fn chat_settlement_refusal(entry: &SessionEntry, error: anyhow::Error) -> anyhow::Error {
    use super::{ErrorKind, RequestError};
    warn!(session = %entry.info.id, error = %format!("{error:#}"),
        "a recorded agent host of a session being restarted may still run");
    if error.is::<RequestError>() {
        return error;
    }
    let whose = settled_process(entry);
    let message = if error.is::<SessionHostUnsettled>() {
        format!(
            "Nothing was restarted because {whose} of this session may still be running \
             ({error:#}). Try again. {DELETE_LOSS} If this persists, you can try deleting the session."
        )
    } else {
        format!(
            "Nothing was restarted because {whose} recorded for this session may still \
             be running ({error:#}). Try again."
        )
    };
    RequestError::new(ErrorKind::Conflict, message).into()
}

/// Without a runtime even the row's own launch is settled, so a
/// refusal can't say the process belongs to an earlier launch.
fn settled_process(entry: &SessionEntry) -> &'static str {
    if entry.direct.is_some() {
        "an earlier agent process"
    } else {
        "an agent process"
    }
}

/// The old chat stays listed with its runtime closed. Its launch and
/// the host supplying the transcript may belong to different generations.
pub(super) struct OldChat<'a> {
    entry: &'a Arc<SessionEntry>,
    launch: &'a farhelm_proto::SessionLaunch,
    replaced_launch: bool,
    /// Undo cannot turn a missing runtime into evidence of an exit.
    restore_unknown: bool,
    earlier: EarlierLaunches,
}

/// A new chat opens a fresh or a named conversation just as Create does.
/// Only undelivered messages survive from an old chat. Pass the same
/// copy to the checkpoint and the fallback for a host that never answers.
pub(super) async fn replace(
    sup: &Supervisor,
    entry: &Arc<SessionEntry>,
    request: &super::replace::ReplaceRequest,
    prepared: super::replace::Prepared,
    opening: relaunch::ReplaceOpening,
    old: impl OldAgent,
    carry: crate::direct_agent::runtime::Recovery,
) -> Result<farhelm_proto::SessionInfo, relaunch::ReplaceFailure> {
    let conversation = request
        .named_start
        .as_ref()
        .map(|named| named.conversation.clone());
    let input = DirectInput {
        session_token: prepared.session_token,
        argv: prepared.argv,
        launch_cwd: prepared.launch_cwd,
        credentials: prepared.credentials.expect("checked chat credentials"),
        phase: if conversation.is_some() {
            crate::agent_kind::LaunchPhase::Resume
        } else {
            crate::agent_kind::LaunchPhase::Start
        },
        start: DirectStart {
            installation: prepared.installation,
            config_overrides: None,
            conversation,
            synthetic_prompt: request.synthetic_prompt,
            initial_prompt: request.prompt.clone(),
            extra_instructions: request.extra_instructions.clone(),
            carried: carry.run.clone(),
            restart: false,
        },
    };
    let new = NewChat {
        entry,
        launch: &prepared.launch,
        fresh: Some(FreshAgent::new(
            entry,
            &opening,
            carry.prompts_only().map(Arc::new),
        )),
    };
    relaunch::replace(sup, entry, opening, old, new, input).await
}

/// The replacement can start without knowing which earlier host
/// supplied the transcript or how to retire it.
struct NewChat<'a> {
    entry: &'a Arc<SessionEntry>,
    launch: &'a farhelm_proto::SessionLaunch,
    fresh: Option<FreshAgent>,
}

/// Carry the checks made before the stop into the one start they authorized.
/// The model and effort still have to come from the generation claim.
struct DirectInput {
    session_token: String,
    argv: Vec<String>,
    launch_cwd: String,
    credentials: RecipeCredentials,
    phase: crate::agent_kind::LaunchPhase,
    start: DirectStart,
}

/// Before publication a lost row leaves the new host and its record
/// to this Restart. The integration snapshot gives the new Restart offer.
struct DirectReplacement {
    host: DirectHost,
    artifacts: LaunchArtifacts,
    integration: IntegrationSnapshot,
    scope: Option<String>,
}

/// Keep the host through cleanup even when a concurrent orderly stop
/// prevented installing its runtime. The reply samples the entry later.
struct PublishedDirect {
    host: DirectHost,
    entry: Arc<SessionEntry>,
}

/// A sweep can fail with no host left. A surviving host can also have
/// a known child that the next sweep must still be able to reach.
#[derive(Default)]
struct UncertainDirectStart {
    remaining: Option<PathBuf>,
    root: Option<ProcessRoot>,
}

impl OldAgent for OldChat<'_> {
    fn gone(&self) -> anyhow::Error {
        super::RequestError::new(
            super::ErrorKind::Conflict,
            "the session was deleted while its restart was being prepared, so nothing \
             was relaunched",
        )
        .into()
    }

    /// The old entry stayed listed through the stop, but its runtime
    /// can no longer serve a viewer. Reconnect while the row still exists.
    async fn refused(&self, sup: &Supervisor) {
        sup.reopen_previous_runtime(self.entry, None).await;
    }

    /// A restored runtime writes under the generation the store returned.
    /// Only a Restart can reach this code with an unsaved undo.
    async fn restore(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        error: anyhow::Error,
        recovery: anyhow::Result<Option<i64>>,
    ) -> anyhow::Error {
        let entry = self.entry;
        let id = &entry.info.id;
        let launch = self.launch;
        let generation = claim.generation;
        let scope = super::launch_scope_unit(id, generation, claim.scoped);
        match recovery {
            Ok(Some(restored)) => {
                let mut entry = relaunch::restored_entry(entry, claim);
                if self.restore_unknown {
                    Arc::get_mut(&mut entry)
                        .expect("Replace always withdrew the capture")
                        .run
                        .recovery = super::LaunchRecovery::Unreadable;
                }
                sup.reopen_previous_runtime(&entry, Some((restored, &claim.prior)))
                    .await;
            }
            // The claim moved on. Its new owner decides what to list.
            Ok(None) => {}
            Err(why) => {
                let old = &entry.direct;
                warn!(session = %id, error = %format!("{why:#}"),
                        start_error = %format!("{error:#}"),
                        "could not restore the run a failed restart replaced");
                // The row still holds the replacement, so the
                // session is published as that, but it reads the
                // previous host: no new one exists, and leaving
                // the closed runtime in place would refuse every
                // later Stop and Restart (R-BQ832). After a
                // Restart with, that host's run is of the launch
                // the row no longer has.
                let mut known = old
                    .as_ref()
                    .map(DirectAgentHandle::known_run)
                    .unwrap_or_default();
                known.replaced_launch |= self.replaced_launch;
                sup.publish_ambiguous_direct_restart(
                    entry,
                    launch,
                    generation,
                    scope,
                    old.as_ref().map(DirectAgentHandle::socket),
                    known,
                )
                .await;
                return unsaved_undo_error(&error, &why).into();
            }
        }
        if claim.agent_instance != entry.agent_instance {
            error.context("starting the new agent process")
        } else {
            error.context("starting the restarted agent process")
        }
    }

    /// The old runtime and the transcript can point to separate hosts.
    /// Retire each record only after confirming its host ended.
    async fn end_old(&self, sup: &Supervisor, interrupted: bool) {
        if interrupted {
            return;
        }
        let id = &self.entry.info.id;
        let earlier = &self.earlier;
        // The launch record to remove names the socket the old runtime
        // read. Its generation can differ from the entry's
        // (`EarlierLaunches::running`). An unconfirmed end leaves the
        // record so the next Restart or Delete can find the host.
        if let Some(old) = &self.entry.direct {
            match sup
                .end_agent_host_adopted(old.socket(), id, old.adopted_process(), false)
                .await
            {
                Ok(()) => {
                    if let Some(running) = earlier.running {
                        LaunchArtifacts::for_launch(&sup.state_dir, id, running)
                            .remove_existing_host_record_best_effort(sup.boot_tag())
                            .await;
                    }
                }
                Err(why) => warn!(session = %id, %why,
                    "could not end a restarted direct agent's previous host; the next Restart \
                     or Delete ends it"),
            }
        }
        // The same for a host the transcript was read from instead: it has no
        // runtime, so it is reached over a new connection, which checks its
        // tag again, or else by the process it was read from (R-5S878).
        if let Some(host) = &earlier.carried {
            match sup
                .end_agent_host_adopted(&host.socket, id, host.process, false)
                .await
            {
                Ok(()) => {
                    LaunchArtifacts::for_launch(&sup.state_dir, id, host.generation)
                        .remove_existing_host_record_best_effort(sup.boot_tag())
                        .await;
                }
                Err(why) => warn!(session = %id, generation = host.generation, %why,
                    "could not end the agent host a restart carried its transcript from; the \
                     next Restart or Delete ends it"),
            }
        }
    }
}

impl NewAgent for NewChat<'_> {
    type Input = DirectInput;
    type Host = DirectReplacement;
    type Published = PublishedDirect;
    type Evidence = UncertainDirectStart;

    fn unconfirmed(&self, error: &anyhow::Error) {
        warn!(session = %self.entry.info.id, error = %format!("{error:#}"),
            "could not confirm this restart durably; publishing it as launching");
    }

    /// Opening a conversation and sending a first prompt both belong to
    /// the protocol. The command itself always starts the agent.
    async fn start(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        scope: Option<String>,
        input: Self::Input,
    ) -> Result<Started<Self::Host>, RelaunchFailure<Self::Evidence>> {
        let id = &self.entry.info.id;
        let launch = self.launch;
        let DirectInput {
            session_token,
            argv,
            launch_cwd,
            credentials,
            phase,
            mut start,
        } = input;
        // Use exactly what the claim kept, even after a reboot when
        // there is no runtime to ask. Only a plain Restart keeps a pair.
        start.config_overrides = claim.direct_config_overrides.clone();
        let generation = claim.generation;
        let integration = IntegrationSnapshot::of(launch);
        let spawned = sup
            .spawn_direct_agent_in_host(
                id,
                &session_token,
                generation,
                claim.agent_instance.as_deref(),
                argv,
                ShellSource::of(launch, crate::agent_kind::LaunchPhase::Start),
                &integration,
                FarhelmArgsMode::of(launch, phase),
                &launch_cwd,
                scope.as_deref(),
                None,
                start,
                credentials,
                self.fresh
                    .as_ref()
                    .and_then(|fresh| fresh.prompts.as_deref()),
            )
            .await;
        let SpawnedDirect {
            host,
            artifacts,
            spawning,
        } = match spawned {
            Ok(spawned) => spawned,
            Err(failure) => {
                return Err(sup
                    .unwind_failed_direct_start(id, generation, scope, failure)
                    .await);
            }
        };
        Ok(Started {
            address: host.name.as_str().to_string(),
            spawning,
            host: DirectReplacement {
                host,
                artifacts,
                integration,
                scope,
            },
        })
    }

    fn interrupt(&self, replacement: Self::Host) {
        replacement.host.handle.close();
    }

    /// A sweep can leave a child to reach even when the host is gone.
    /// Only reconnect if the replacement host itself may remain.
    async fn ambiguous(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        error: anyhow::Error,
        UncertainDirectStart { remaining, root }: Self::Evidence,
        _scope_cleanup_unconfirmed: bool,
    ) -> anyhow::Error {
        let entry = self.entry;
        let id = &entry.info.id;
        let launch = self.launch;
        let generation = claim.generation;
        let scope = super::launch_scope_unit(id, generation, claim.scoped);
        let mut known = KnownRun {
            pinned_child: root,
            ..KnownRun::default()
        };
        if let Some(fresh) = &self.fresh {
            sup.publish_fresh(|| {
                let direct = remaining
                    .as_deref()
                    .filter(|_| !sup.hosts_stopping())
                    .map(|socket| {
                        if let Some(prompts) = fresh.prompts.as_deref() {
                            known.recovery = prompts.clone();
                        }
                        sup.start_direct_runtime_as(
                            id,
                            generation,
                            claim.agent_instance.as_deref(),
                            launch.agent_kind(),
                            socket,
                            false,
                            known,
                        )
                    });
                let mut published = fresh.entry(
                    entry,
                    launch,
                    claim,
                    None,
                    direct,
                    crate::store::LastOutcome::Launching,
                );
                if published.direct.is_none() {
                    published.run.leftover_child = root;
                }
                published
            })
            .await;
            sup.hint_sessions_changed();
            return error;
        }
        // A replacement that never answers can't supply its
        // initial checkpoint. Adoption discards the fallback.
        if remaining.is_some()
            && let Some(prompts) = entry.previous_prompts()
        {
            known.recovery = Arc::unwrap_or_clone(prompts);
        }
        sup.publish_ambiguous_direct_restart(
            entry,
            launch,
            generation,
            scope,
            remaining.as_deref(),
            known,
        )
        .await;
        error.context("starting the restarted agent process")
    }

    /// On deletion give up only the new host. A chat does no process
    /// sweep here and leaves no cleanup for startup (R-9A5TQ).
    async fn tear_down(
        &self,
        sup: &Supervisor,
        _claim: &RelaunchClaim,
        replacement: &Self::Host,
    ) -> Vec<String> {
        let id = &self.entry.info.id;
        let DirectReplacement {
            host, artifacts, ..
        } = replacement;
        host.handle.close();
        if let Err(why) = sup
            .end_agent_host_adopted(&host.socket, id, host.handle.adopted_process(), false)
            .await
        {
            warn!(session = %id, %why,
                "the agent host of a restart that raced a delete may still be running");
        } else {
            artifacts.remove_host_record_best_effort().await;
        }
        Vec::new()
    }

    /// A chat reports its own teardown failures in the log. Preserve
    /// any errors the old agent needs included in the reply.
    async fn deleted(
        &self,
        _sup: &Supervisor,
        _claim: &RelaunchClaim,
        _host: Self::Host,
        teardown: Vec<String>,
    ) -> anyhow::Error {
        let message = if self.fresh.is_some() {
            "the session was deleted while its agent was being replaced"
        } else {
            "the session was deleted while it was being restarted"
        };
        let message = if teardown.is_empty() {
            message.to_owned()
        } else {
            format!("{message}: {}", teardown.join("; "))
        };
        super::RequestError::new(super::ErrorKind::Conflict, message).into()
    }

    /// An orderly stop sets its flag under the same lock as the map
    /// insert. Check both the new runtime and the surviving tabs there.
    async fn publish(
        &self,
        sup: &Supervisor,
        claim: &RelaunchClaim,
        replacement: Self::Host,
        outcome: crate::store::LastOutcome,
        _confirmed: bool,
    ) -> Self::Published {
        let entry = self.entry;
        let id = &entry.info.id;
        let launch = self.launch;
        let generation = claim.generation;
        let DirectReplacement {
            host,
            integration,
            scope,
            ..
        } = replacement;
        if let Some(fresh) = &self.fresh {
            let published = sup
                .publish_fresh(|| {
                    let direct = sup
                        .publishable_direct(Some(host.clone()))
                        .map(|host| host.handle);
                    fresh.entry(entry, launch, claim, None, direct, outcome)
                })
                .await;
            return PublishedDirect {
                host,
                entry: published,
            };
        }
        let restart_offer = {
            let capture = entry.run.capture.lock().expect("capture mutex poisoned");
            integration.restart_offer(
                capture.committed_conversation(),
                capture.committed_ownership_version().unwrap_or(0),
            )
        };
        // The new entry's stored metadata: the launch this generation runs
        // and nothing about how the previous run went. It is not the reply:
        // the live fields (status, tabs, activity, notifications, host
        // availability) are projected from the published entry once the old
        // host is dealt with, below.
        let mut info = entry.info.clone();
        info.invocation = launch.display_command();
        info.agent_kind = launch.agent_kind();
        info.launch = launch.clone();
        info.status = farhelm_proto::SessionStatus::Unknown;
        info.annotation = None;
        info.restart_offer = restart_offer;
        info.terminal_missing = false;
        let published = {
            let mut sessions = sup.sessions.lock().await;
            let direct = sup
                .publishable_direct(Some(host.clone()))
                .map(|host| host.handle);
            let published = super::relaunched_entry_with(
                entry, info, None, direct, generation, scope, outcome, false,
            );
            sessions.insert(id.clone(), Arc::clone(&published));
            sup.release_relaunch_tabs(id);
            // The shell tabs ride in the session cells the new entry shares;
            // after an orderly stop began they stop with it.
            sup.fence_republished_tabs(&entry.session.host_tabs);
            published
        };
        PublishedDirect {
            host,
            entry: published,
        }
    }

    fn published(&self, sup: &Supervisor, published: &Self::Published) {
        let id = &self.entry.info.id;
        let host = &published.host;
        // Chat sends its publication hint after releasing the scan guard.
        sup.hint_sessions_changed();
        info!(session = %id, socket = %host.socket.display(),
            "direct agent restarted in a fresh agent host");
    }

    /// Sample live state after cleanup. The helm records the reply over
    /// its row (R-86HKJ). The entry's stored metadata alone would omit
    /// open tabs and let Delete skip its question (R-PAD9D).
    fn reply(&self, published: Self::Published) -> farhelm_proto::SessionInfo {
        crate::service::status::entry_info(&published.entry)
    }
}

impl Supervisor {
    /// A chat always sweeps, even on a failed spec write. Undo requires
    /// both a confirmed sweep and proof that no host or starter remains.
    async fn unwind_failed_direct_start(
        &self,
        id: &str,
        generation: i64,
        scope: Option<String>,
        failure: HostSpawnFailure,
    ) -> RelaunchFailure<UncertainDirectStart> {
        // Publication unwinds its own link on a late failure.
        // An existing spec may belong to another attempt.
        let (mut error, left, failed) = match failure {
            HostSpawnFailure::Spec(error) => (error, HostLeft::Nothing, None),
            HostSpawnFailure::Host {
                error,
                left,
                artifacts,
            } => (error, left, Some(artifacts)),
            // A simulated crash must leave the launch untouched. The direct
            // spawn has no interrupt seam today.
            #[cfg(any(test, feature = "test-seams"))]
            HostSpawnFailure::Interrupted(error) => {
                return RelaunchFailure::uncertain(error, Default::default());
            }
        };
        // Pin the child over the connection that ends its host. Without
        // a confirmed scope that root may be the only way to reach an
        // agent that ignored the hangup or its unmarked tree (R-KQHJK,
        // R-SB991). Fence the starter next. Until then, another host
        // could still consume the spec and start a child after the sweep.
        let (remaining, child) = match left {
            HostLeft::Nothing => (None, Ok(None)),
            HostLeft::MayRemain { socket } => {
                // A root read before the end or the fence failed
                // still roots the sweep below: that agent may outlive
                // its host.
                let EndedStart { ended, child } = self
                    .end_agent_host_rooted(&socket, id, UnreadChild::LeaveUnreadHost)
                    .await;
                // While the host may still run, the host error
                // already keeps this launch and its runtime. Sweep
                // any known root. Once the host ended, an unread
                // child must itself prevent restoring the old run
                // and force the marker sweep (R-KQHJK).
                let child = if ended.is_ok() {
                    child
                } else {
                    Ok(child.unwrap_or_default())
                };
                let ended = match ended {
                    Ok(()) => {
                        self.fence_failed_direct_start(
                            id,
                            generation,
                            failed
                                .as_ref()
                                .expect("a possible host has a published spec"),
                        )
                        .await
                    }
                    Err(why) => Err(why),
                };
                match ended {
                    Ok(()) => (None, child),
                    Err(why) => {
                        warn!(session = %id, socket = %socket.display(), error = %format!("{why:#}"),
                            "a failed restart's agent host may still be running");
                        let advice = rollback_advice(&why, true);
                        error = error.context(format!(
                            "An agent process may still be starting or running. {advice} Original error"
                        ));
                        (Some(socket), child)
                    }
                }
            }
        };
        // The failed launch's unconsumed spec (with its waypoint and
        // handoff) goes once no new host can remain to consume it,
        // whatever the sweep finds: left behind, it would read to
        // the observer as this generation's wrapper failure once the
        // previous agent's exit is seen ("the agent was never
        // started"), and it holds the session's spawn credential.
        // The launch record and any sentinel stay
        // ([`Self::settle_earlier_agent_hosts`], or Delete's
        // `Supervisor::session_hosts`, settle the launch by them,
        // sweeping a scope this sweep could not confirm empty).
        if remaining.is_none()
            && let Some(failed) = &failed
        {
            error = failed.remove_unconsumed_relaunch_fail_closed(error).await;
        }
        // The test seam runs where the sweep starts, so a test can
        // see what the unwind finished before sweeping.
        let injected = self
            .seams
            .faults
            .failed_direct_restart_sweep_fault()
            .map(|fault| fault());
        // The child may have run for a moment in the new scope.
        let root = child.as_ref().ok().copied().flatten();
        let scoped = scope.is_some();
        let swept = self.sweep_failed_start(id, scope, child).await;
        let swept = match injected {
            Some(Err(why)) => swept.and_then(|_| Err(anyhow::Error::msg(why))),
            Some(Ok(())) | None => swept,
        };
        if remaining.is_none() && swept.is_ok() {
            // Chat sweeps even on a spec error. Only a published spec
            // can have led to an attempted host launch.
            if failed.is_none() {
                return RelaunchFailure::before_spawn(error);
            }
            return RelaunchFailure::definitive(error);
        }
        if let Err(why) = swept {
            warn!(session = %id, error = %format!("{why:#}"),
                "could not confirm a failed restart's processes gone");
            error = error.context(format!(
                "and the failed launch's process tree could not be swept ({why:#})"
            ));
            // Only a failed sweep can leave a chat's scope to startup.
            // Check for deletion now, before recovery republishes the run.
            if scoped {
                self.leave_failed_direct_restart_scope(id, generation).await;
            }
        }
        RelaunchFailure::uncertain(error, UncertainDirectStart { remaining, root })
    }

    /// After a Delete that failed closed (`finish_teardown`): republish
    /// session `entry` with a fresh runtime on its host when the teardown
    /// had already closed the one it had, as a failed Restart does
    /// ([`Self::reopen_previous_runtime`]). An entry without a runtime, or
    /// whose runtime the teardown never reached, is left as it is.
    ///
    /// The decision reads the handle's own closed flag, which `close()`
    /// sets before it returns, not the published `Link`: the runtime's task
    /// publishes `Closed` only once it wakes, so a teardown that failed
    /// right after closing would otherwise find `Connected`, skip the
    /// reopen and leave the session on a runtime that serves nothing.
    pub(crate) async fn reopen_closed_direct_runtime(&self, entry: &SessionEntry) {
        if entry
            .direct
            .as_ref()
            .is_some_and(DirectAgentHandle::is_closed)
        {
            self.reopen_previous_runtime(entry, None).await;
        }
    }

    /// Republish session `entry`, whose runtime a Restart or Delete closed,
    /// with a fresh runtime reading its previous host, so the session shows
    /// that host's transcript and status again. A supervisor already
    /// stopping leaves the host to the next one, as
    /// [`Self::publishable_direct`] does for a new host.
    ///
    /// `aborted` is the generation a failed Restart claimed and the run the
    /// store restored under it. The entry takes that generation, as a
    /// terminal Restart's does: every write the entry fences (its exit, its
    /// conversation commit) would otherwise name a generation the store has
    /// moved past, and land nowhere. Its runtime still reads the previous
    /// host, whose tag names the earlier generation, which a runtime adopts
    /// (`runtime::tag_is_adoptable`). Without `aborted` the entry keeps its
    /// own generation and outcome.
    ///
    /// An entry that stood for a later launch the start could not read still
    /// does, with its own outcome, whatever a failed Restart restored
    /// ([`super::RunCells::recovery`]): the restored row may have
    /// the confirmed address of a launch the entry never had a runtime for,
    /// and taking it as confirmed would end that launch's host without
    /// carrying its history (R-BQ832).
    pub(super) async fn reopen_previous_runtime(
        &self,
        entry: &SessionEntry,
        aborted: Option<(i64, &crate::store::PriorRun)>,
    ) {
        let id = &entry.info.id;
        let generation = aborted.map_or(entry.generation, |(generation, _)| generation);
        // The stop check and the start happen under the session map's lock,
        // which the orderly stop holds while it sets `stopping` (R-4TAK1): a
        // runtime started here is then either refused because the stop has
        // begun or in the map before the stop closes what the map holds.
        // Checked before taking the lock, a stop could begin in between and
        // close the map without this runtime, which would then outlive it.
        let mut sessions = self.sessions.lock().await;
        let direct = entry
            .direct
            .as_ref()
            .filter(|_| !self.hosts_stopping())
            .map(|old| {
                self.start_direct_runtime_as(
                    id,
                    generation,
                    entry.agent_instance.as_deref(),
                    entry.snapshot.kind,
                    old.socket(),
                    false,
                    // A host that has died or hangs is never adopted again.
                    // Without this the new runtime would have lost the
                    // processes a later Stop, Restart or Delete must reach,
                    // and what the user did last (`KnownRun`).
                    old.known_run(),
                )
            });
        // A new runtime starts without a core even if this launch already
        // reported. In that case the helm can keep its last live reading.
        let recovery = match entry.run.recovery {
            super::LaunchRecovery::AwaitingFirstState
                if entry.direct.as_ref().is_some_and(|old| {
                    old.followed_a_run() || !entry.run.recovery.awaiting_first_state(&old.status())
                }) =>
            {
                super::LaunchRecovery::Ordinary
            }
            state => state,
        };
        let (outcome, launch_boot_ended) = match aborted {
            Some((_, prior)) if !recovery.unreadable() => {
                (prior.outcome.clone(), prior.launch_boot_ended)
            }
            _ => (
                entry
                    .run
                    .outcome
                    .lock()
                    .expect("outcome mutex poisoned")
                    .clone(),
                entry.run.launch_boot_ended,
            ),
        };
        let mut republished = super::relaunched_entry_with(
            entry,
            entry.info.clone(),
            None,
            direct,
            generation,
            entry.scope.clone(),
            outcome,
            launch_boot_ended,
        );
        Arc::get_mut(&mut republished)
            .expect("an entry nothing else holds yet")
            .run
            .recovery = recovery;
        sessions.insert(id.clone(), republished);
        self.fence_republished_tabs(&entry.session.host_tabs);
        drop(sessions);
        self.hint_sessions_changed();
    }

    /// Publish session `entry` under the `generation` a failed Restart
    /// claimed, when the row keeps that generation and `Launching`: the
    /// failure could not be confirmed definitive, or undoing it could not be
    /// saved (R-C0AHZ). The entry reads the agent host at `socket`, so the
    /// session shows what that host holds and Stop and Restart reach it. Which
    /// host that is depends on what failed:
    ///
    /// - The new host, when it could not be confirmed ended. Delete and the
    ///   next start's reload reach it too.
    /// - The previous one, when the undo could not be saved (R-BQ832). Only
    ///   this process reads it: the row has no address, and a reload follows
    ///   only the row's own launch (R-HQJ57).
    /// - None, when the new host is gone but its processes could not be
    ///   confirmed swept, or when the undo could not be saved and the session
    ///   had no runtime to reopen. The launch records name the hosts for the
    ///   next Restart or Delete to settle.
    ///
    /// `known` is what is known of the run on that host. For a new host it
    /// keeps the previous prompts until adoption and holds the child the
    /// unwind pinned there, if any. The sweep may not have
    /// confirmed it ended, and the runtime may never adopt that host to pin it
    /// itself (R-KQHJK). Without a `socket` the entry keeps the prompts
    /// but loses the pin. On a launch with no scope, nothing then reaches an
    /// unmarked child that the failed sweep left running. That takes a failed
    /// start and a failed sweep together, which R-XJFA6 accepts. For the
    /// previous host it is all that was known, marked when that host's launch
    /// is no longer the row's ([`KnownRun::replaced_launch`]).
    async fn publish_ambiguous_direct_restart(
        &self,
        entry: &Arc<SessionEntry>,
        launch: &farhelm_proto::SessionLaunch,
        generation: i64,
        scope: Option<String>,
        socket: Option<&Path>,
        known: KnownRun,
    ) {
        let id = &entry.info.id;
        let mut info = entry.info.clone();
        info.invocation = launch.display_command();
        info.agent_kind = launch.agent_kind();
        info.launch = launch.clone();
        info.status = farhelm_proto::SessionStatus::Unknown;
        // Under the session map's lock, for the reason
        // `reopen_previous_runtime` gives (R-4TAK1).
        let mut sessions = self.sessions.lock().await;
        let direct = socket.filter(|_| !self.hosts_stopping()).map(|socket| {
            let kind = launch.agent_kind();
            self.start_direct_runtime_as(
                id,
                generation,
                entry.agent_instance.as_deref(),
                kind,
                socket,
                false,
                known,
            )
        });
        let published = super::relaunched_entry_with(
            entry,
            info,
            None,
            direct,
            generation,
            scope,
            crate::store::LastOutcome::Launching,
            false,
        );
        sessions.insert(id.clone(), published);
        self.release_relaunch_tabs(id);
        self.fence_republished_tabs(&entry.session.host_tabs);
        drop(sessions);
        self.hint_sessions_changed();
    }

    // ---- Orphan reclaim ----------------------------------------------------------

    /// The startup reclaim of orphaned agent hosts (R-7NVTN's approved
    /// extension of R-AVBFC to agent hosts, R-45HRB): end every agent host
    /// whose tag names a session nothing here knows, clear the launch records
    /// of record-only sessions whose hosts are gone, and leave everything
    /// else.
    ///
    /// The pass runs as a task of its own under `deadline`, the one the
    /// terminal reclaim and the scope-cleanup retry share (R-S9BVK): a pass
    /// still running then is aborted, and one that panics is a log line, so
    /// neither keeps the supervisor from binding. Whatever it had not
    /// settled is left for the next start: a pass cut short between steps
    /// may leave an ended host's socket file, or a record whose socket file
    /// it already removed, both of which the next start's pass settles.
    ///
    /// Kept apart from the terminal reclaim (`host_reclaim`) on purpose: a
    /// terminal host directory in a refused shape stops only that reclaim,
    /// and a refused agent socket directory only this one (R-XA5BZ; R-9K9QQ
    /// and R-45HRB for the agent one).
    pub(super) async fn reclaim_orphaned_agent_hosts(
        self: &Arc<Self>,
        deadline: tokio::time::Instant,
    ) {
        let mut pass = tokio::spawn({
            let sup = Arc::clone(self);
            async move { sup.reclaim_agent_hosts_pass().await }
        });
        match tokio::time::timeout_at(deadline, &mut pass).await {
            Ok(Ok(())) => {}
            Ok(Err(join)) => {
                tracing::error!(error = %join,
                    "the startup reclaim of orphaned agent hosts failed; what it had not settled \
                     is left for the next start");
            }
            Err(_) => {
                // Waited for, not only asked to stop: the supervisor binds
                // next, and nothing of this pass may still run beside a
                // client's request then (R-ZBTJ4), as the terminal reclaim
                // waits for its own tasks.
                pass.abort();
                let _ = pass.await;
                warn!("the agent host reclaim ran out of time; the rest waits for the next start");
            }
        }
    }

    /// One pass of [`Self::reclaim_orphaned_agent_hosts`], unbounded: the
    /// caller owns the deadline and the panic boundary.
    ///
    /// Known is the terminal reclaim's rule (R-S3JXN): a row or create
    /// reservation in any state, or a launch record by its file name, so a
    /// database that went backwards costs no running agent (R-ZS4XF). A
    /// database that knows no session at all, pending Restart cleanups that
    /// cannot be read, or a launch directory that cannot be listed whole
    /// reclaim nothing.
    ///
    /// Three kinds of socket are never contacted by the scan: the ones the
    /// session map's runtimes hold (a connection would take the host over
    /// from its runtime), the ones a pending Restart scope cleanup's record
    /// names (that cleanup's startup retry runs beside this pass and owns
    /// them, R-3QJK3), and the ones a record-only session's record names
    /// (settled first, through the record, R-QGMNC). A host that cannot be
    /// read (no answer, busy, another protocol, a tag this build cannot
    /// read) is left alone (R-3PDFZ).
    async fn reclaim_agent_hosts_pass(&self) {
        if let Some(gate) = self.seams.faults.agent_reclaim_gate() {
            gate().await;
        }
        let Ok(Some(dir)) = crate::hosts::existing_agents_dir(&self.state_dir) else {
            return;
        };
        let stored = match self.store.known_session_ids().await {
            Ok(stored) if !stored.is_empty() => stored,
            Ok(_) => return,
            Err(error) => {
                warn!(error = %format!("{error:#}"),
                    "could not read which sessions exist; reclaiming no agent host this start");
                return;
            }
        };
        let pending: std::collections::HashSet<(String, i64)> =
            match self.store.pending_scope_cleanups().await {
                Ok(pending) => pending.into_iter().collect(),
                Err(error) => {
                    warn!(error = %format!("{error:#}"),
                        "could not read pending restart cleanups; reclaiming no agent host this \
                         start");
                    return;
                }
            };
        // Held hosts by socket name, not path: a runtime's socket is spelled
        // from the absolute state directory, the scanned ones from it as
        // given, and a path that merely spells the same socket differently
        // must never let the reclaim connect to (and take over) a held host.
        let mut skip = self.held_agent_sockets().await;
        let Some(listed) = self.listed_agent_records(&stored, &pending).await else {
            return;
        };
        skip.extend(listed.retry_sockets);
        skip.extend(
            listed
                .record_only
                .iter()
                .map(|item| item.record.socket.clone()),
        );
        for item in listed.record_only {
            self.settle_record_only_agent_launch(item).await;
        }
        let Ok(mut entries) = tokio::fs::read_dir(&dir).await else {
            return;
        };
        while let Ok(Some(entry)) = entries.next_entry().await {
            let name = entry.file_name();
            let Some(name) = name.to_str().and_then(HostName::parse) else {
                continue;
            };
            if skip.contains(&name) {
                continue;
            }
            let socket = name.socket_in(&dir);
            let (connection, info) =
                match AgentConnection::connect_with(&socket, ClientDeadlines::default()).await {
                    Ok(connected) => connected,
                    Err(ConnectError::Gone(_)) => {
                        self.remove_ended_socket(&socket).await;
                        continue;
                    }
                    Err(_) => continue,
                };
            let Ok(tag) = HostTag::decode(&info.tag) else {
                continue;
            };
            if stored.contains(&tag.session_id) || listed.recorded.contains(&tag.session_id) {
                continue;
            }
            warn!(session = %tag.session_id, socket = %socket.display(),
                "an agent host is known to no session here; ending it");
            if connection.shutdown().await.is_ok() {
                self.remove_ended_socket(&socket).await;
            }
        }
    }

    /// One listing of the launch directory for the agent-host reclaim, or
    /// `None` when it cannot be listed whole, since a record not read could
    /// leave a known host looking orphaned (R-S3JXN).
    ///
    /// Every session a launch file is named for counts as known, whatever
    /// the file holds. Beyond that, only launch records (R-RDTSP) in
    /// the agent format are read, and only regular files, so a FIFO named
    /// like a record cannot hold the start: a pending Restart cleanup's
    /// record for the socket the scan must leave to the retry, and a
    /// record-only session's for settling. A record of either kind that
    /// cannot be read names no socket, but its session is known by its
    /// name, so the scan still never ends its host.
    async fn listed_agent_records(
        &self,
        stored: &std::collections::HashSet<String>,
        pending: &std::collections::HashSet<(String, i64)>,
    ) -> Option<ListedAgentRecords> {
        let mut listed = ListedAgentRecords::default();
        let mut entries = match tokio::fs::read_dir(self.state_dir.join("launch")).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(listed),
            Err(_) => return None,
        };
        loop {
            let entry = match entries.next_entry().await {
                Ok(Some(entry)) => entry,
                Ok(None) => return Some(listed),
                Err(_) => return None,
            };
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Some((session_id, of)) = crate::launch::parse_launch_file_name(&name) else {
                continue;
            };
            listed.recorded.insert(session_id.to_string());
            let crate::launch::LaunchFileOf::Launch(generation) = of else {
                continue;
            };
            // A stored session's own records are its Restart's and Delete's
            // to settle; only a retried cleanup's and a record-only
            // session's are read here.
            let retried = pending.contains(&(session_id.to_string(), generation));
            if !name.ends_with(".host") || (stored.contains(session_id) && !retried) {
                continue;
            }
            let path = entry.path();
            if !entry.file_type().await.is_ok_and(|kind| kind.is_file()) {
                warn!(record = %path.display(),
                    "a launch record is not a regular file; leaving it, and its session's agent \
                     hosts with it");
                continue;
            }
            let record = match read_agent_launch_record(&path).await {
                Ok(Some(record)) => record,
                // A terminal host's record: the terminal reclaim's.
                Ok(None) => continue,
                Err(error) => {
                    warn!(record = %path.display(), error = %format!("{error:#}"),
                        "an agent launch record cannot be read; leaving it, and its session's \
                         agent hosts with it");
                    continue;
                }
            };
            if retried {
                listed.retry_sockets.insert(record.socket);
            } else {
                listed.record_only.push(RecordOnlyAgentLaunch {
                    session_id: session_id.to_string(),
                    generation,
                    path,
                    record,
                });
            }
        }
    }

    /// Settle one record-only session's agent launch record (R-QGMNC,
    /// R-CKFZJ): its first stage is fenced and its socket checked by the
    /// rules a Restart's settle uses ([`Self::check_recorded_agent_host`]),
    /// and once nothing serves the socket, its socket file and the record
    /// are removed. A live host tagged for that launch is left running,
    /// without the database warning the terminal reclaim gives (the session
    /// cannot be listed, but its record keeps it known at every start until
    /// its host ends); anything else at the socket is left with the record.
    async fn settle_record_only_agent_launch(&self, item: RecordOnlyAgentLaunch) {
        let RecordOnlyAgentLaunch {
            session_id,
            generation,
            path,
            record,
        } = item;
        match self
            .check_recorded_agent_host(&session_id, generation, &path, &record)
            .await
        {
            // The check removed the socket file already.
            Ok(CheckedLaunchHost::Gone) => match tokio::fs::remove_file(&path).await {
                Ok(()) => {
                    info!(session = %session_id, record = %path.display(),
                        "removed the launch record of an agent host that has ended");
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    warn!(record = %path.display(), %error,
                        "an ended agent host's launch record could not be removed; the next start \
                         tries again");
                }
            },
            // The connection that read its tag closes here, leaving the host
            // as it was.
            Ok(CheckedLaunchHost::Ours { .. }) => {}
            Err(error) => {
                info!(record = %path.display(), error = %format!("{error:#}"),
                    "left a record-only session's agent launch record and its host as they are");
            }
        }
    }
}

/// What the agent-host reclaim's one listing of the launch directory found
/// ([`Supervisor::listed_agent_records`]).
#[derive(Default)]
struct ListedAgentRecords {
    /// Every session a launch file is named for.
    recorded: std::collections::HashSet<String>,
    /// The sockets pending Restart scope cleanups' records name, which only
    /// the startup retry of those cleanups may contact (R-3QJK3).
    retry_sockets: std::collections::HashSet<HostName>,
    /// The agent launch records of sessions only their records know.
    record_only: Vec<RecordOnlyAgentLaunch>,
}

/// An agent launch record of a session the store does not know, which the
/// reclaim settles ([`Supervisor::settle_record_only_agent_launch`]).
struct RecordOnlyAgentLaunch {
    session_id: String,
    generation: i64,
    path: PathBuf,
    record: AgentLaunchRecord,
}

#[cfg(all(test, target_os = "linux"))]
mod failed_restart_tests {
    use super::*;

    /// Finding the socket vacant on the first attempt to end the host
    /// doesn't settle the start. The helper must report a late answer
    /// and leave that host alone. Direct spawn has no hook for forcing
    /// MayRemain, so this stops at the verdict. It doesn't exercise the
    /// caller's sweep or publication of the replacement as launching.
    #[farhelm_testtrace::test(flavor = "multi_thread")]
    async fn failed_direct_restart_checks_again_after_the_starter_ends() {
        use super::super::{host_restart::waiting_replacement, tests::StateDir};
        use crate::hosts;

        for late in [false, true] {
            let state = StateDir::new();
            let id = uuid::Uuid::new_v4().to_string();
            let name = hosts::free_agent_host_name(state.path()).unwrap();
            let socket = name.socket_in(&hosts::agents_dir(state.path()));
            let (sup, starter) =
                waiting_replacement(state.path(), crate::scope::ScopeManager::disabled(), {
                    let dir = state.path().to_path_buf();
                    let name = name.clone();
                    let tag = HostTag {
                        session_id: id.clone(),
                        created_ns: hosts::tag::creation_stamp(),
                        role: HostRole::Agent {
                            generation: 2,
                            agent_instance: None,
                        },
                    };
                    move || {
                        late.then(|| {
                            hosts::start_agent_host(
                                &hosts::test_program::unit_test_host_program(),
                                &dir,
                                name.clone(),
                                AgentChildSpec {
                                    argv: vec!["/bin/true".into()],
                                    cwd: dir.clone(),
                                    env: vec![],
                                    journal_cap: DEFAULT_AGENT_JOURNAL_CAP,
                                    initial_checkpoint: None,
                                },
                                &tag,
                            )
                            .unwrap()
                        })
                    }
                })
                .await;
            let failed = LaunchArtifacts::for_launch(state.path(), &id, 2);
            let record = AgentLaunchRecord {
                socket: name,
                starter,
            }
            .encode();
            std::fs::write(failed.host(), &record).unwrap();
            assert!(starter.is_running().unwrap());
            assert!(matches!(
                AgentConnection::connect_with(&socket, ClientDeadlines::default()).await,
                Err(ConnectError::Gone(_))
            ));
            assert!(matches!(
                sup.end_agent_host_rooted(&socket, &id, UnreadChild::LeaveUnreadHost)
                    .await,
                EndedStart {
                    ended: Ok(()),
                    child: Ok(None),
                }
            ));
            assert!(starter.is_running().unwrap());

            let result = sup.fence_failed_direct_start(&id, 2, &failed).await;
            assert!(!starter.is_running().unwrap());
            assert_eq!(std::fs::read_to_string(failed.host()).unwrap(), record);
            if late {
                let error = result.unwrap_err();
                assert!(
                    format!("{error:#}").contains("is still running"),
                    "{error:#}"
                );
                let (connection, info) =
                    AgentConnection::connect_with(&socket, ClientDeadlines::default())
                        .await
                        .unwrap();
                let tag = HostTag::decode(&info.tag).unwrap();
                assert_eq!(tag.session_id, id);
                assert_eq!(
                    tag.role,
                    HostRole::Agent {
                        generation: 2,
                        agent_instance: None
                    }
                );
                sup.shut_down_agent_host(&socket, connection).await.unwrap();
            } else {
                result.expect("nothing started");
            }
        }
    }
}

#[cfg(test)]
mod refusal_tests {
    use super::{
        DELETE_LOSS, NotReached, recorded_agent_mismatch, rollback_advice,
        unconfirmed_agent_shutdown,
    };
    use crate::hosts::tag::TAG_VERSION;
    use crate::hosts::{HostsDirError, UnreadableTag};

    /// The host and the launch fence wrap folder errors differently.
    /// Neither can make an unsafe folder or foreign host deletable.
    #[test]
    fn rollback_advice_survives_context() {
        let unsafe_dir = NotReached::Folder(HostsDirError::WrongMode {
            what: "agent",
            path: "agents".into(),
            mode: 0o755,
        });
        let io = HostsDirError::Io {
            what: "agent",
            path: "agents".into(),
            source: std::io::Error::other("busy"),
        };
        let advice = |e: anyhow::Error, restart| rollback_advice(&e.context("failed"), restart);
        let fix = advice(unsafe_dir.into(), true);
        assert!(fix.contains("0700") && fix.contains("restarting") && !fix.contains(DELETE_LOSS));
        let retry = advice(io.into(), false);
        assert!(retry.contains(DELETE_LOSS) && retry.contains("check the folder"));
        assert!(!advice(NotReached::Refused("foreign".into()).into(), false).contains("delet"));
        assert!(advice(anyhow::anyhow!("busy"), true).contains(DELETE_LOSS));
    }

    /// A different process can answer after the one we saw ended.
    /// An unconfirmed shutdown must identify the PID as historical.
    #[test]
    fn an_unconfirmed_shutdown_names_only_the_last_known_process() {
        let message = unconfirmed_agent_shutdown(123);
        assert!(message.contains("last saw process 123"), "{message}");
    }

    /// Retrying against a newer tag requires an update. A malformed
    /// tag or version zero gives no such reason to update.
    #[test]
    fn only_a_newer_recorded_agent_calls_for_an_update() {
        for (error, update) in [
            (UnreadableTag::UnknownVersion(TAG_VERSION + 1), true),
            (UnreadableTag::UnknownVersion(0), false),
            (UnreadableTag::Malformed("bad tag"), false),
        ] {
            let message = recorded_agent_mismatch(&Err(error), "s1");
            assert_eq!(
                message.contains("update Farhelm on this host first"),
                update,
                "{message}"
            );
        }
    }
}

#[cfg(test)]
mod listed_status_tests {
    use super::listed_status;
    use crate::direct_agent::DirectStatus;
    use crate::direct_agent::checkpoint::ExitV1;
    use crate::direct_agent::driver::DriverPhase;
    use crate::direct_agent::runtime::{CoreStatus, Link, Stopped};
    use farhelm_proto::SessionStatus;

    /// Going from a restart straight into a turn leaves the status
    /// Running. The status watch still owes the helm a refresh so it
    /// can play the sound when that turn finishes.
    #[test]
    fn ending_restart_startup_alone_changes_the_listing() {
        let starting = DirectStatus {
            link: Link::Connected,
            core: Some(CoreStatus {
                run_id: None,
                phase: DriverPhase::Starting,
                turn: None,
                compacting: false,
                waiting: false,
                exit: None,
                error: None,
                last_activity_ms: 0,
                conversation: None,
                yolo_latched: false,
                permission_summary: None,
                ended_before_opening: false,
                restart_settling: true,
                has_background_work: false,
                background_work_unknown: false,
            }),
            refused_before: false,
        };
        let mut working = starting.clone();
        working.core.as_mut().unwrap().restart_settling = false;
        assert_eq!(starting.session_status(), SessionStatus::Running);
        assert_eq!(working.session_status(), SessionStatus::Running);
        assert!(listed_status(&starting) != listed_status(&working));

        // A staged elevation alone must also wake a helm whose session
        // is still Running. No observed switch has taken place yet.
        let mut pending = working.clone();
        pending.core.as_mut().unwrap().permission_summary = Some(
            farhelm_proto::direct_agent::permissions::PermissionSummary {
                pending_elevation: true,
                ..Default::default()
            },
        );
        assert_eq!(working.session_status(), pending.session_status());
        assert_eq!(working.yolo_latched(), pending.yolo_latched());
        assert!(listed_status(&working) != listed_status(&pending));
    }

    /// Why: the status watch hints connected helms only when what this
    /// runtime contributes to the listing changes (R-MQYER), and an Error
    /// row takes its `agent_ended` from the runtime's liveness answer, the
    /// durable record's Error included. A failed runtime whose witnessed exit
    /// stops counting (its host refused for good) reports the same failure
    /// as before, so a watch that missed the difference would leave the app
    /// showing a failed agent as ended, and its Delete and Replace unguarded,
    /// until the next backstop poll.
    ///
    /// Specified: two runtime statuses that agree on the failure, the run,
    /// the missing host, the YOLO latch and the conversation, and differ only
    /// in the refusal and so in whether the agent is known ended, compare as
    /// different.
    #[test]
    fn a_change_in_whether_the_agent_ended_alone_changes_the_listing() {
        let core = CoreStatus {
            run_id: None,
            phase: DriverPhase::Ready,
            turn: None,
            compacting: false,
            waiting: false,
            exit: Some(ExitV1 {
                code: Some(1),
                signal: None,
            }),
            error: Some("the agent closed its output".into()),
            last_activity_ms: 0,
            conversation: None,
            yolo_latched: false,
            permission_summary: None,
            ended_before_opening: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
        };
        let witnessed = DirectStatus {
            link: Link::Connected,
            core: Some(core.clone()),
            refused_before: false,
        };
        let refused = DirectStatus {
            link: Link::Unavailable {
                retry_refusal: None,
                reason: "the host cannot be used".into(),
                stopped: Some(Stopped::Unusable),
                run_id: None,
            },
            core: Some(core),
            refused_before: false,
        };
        // The Error carries the same answer as its `agent_ended`, so the
        // premise compares the word and its text.
        let detail = |status: &DirectStatus| match status.session_status() {
            SessionStatus::Error { detail, .. } => detail,
            other => panic!("the premise: a failed agent's Error, got {other:?}"),
        };
        assert_eq!(
            (
                detail(&witnessed),
                witnessed.run_id(),
                witnessed.host_missing()
            ),
            (detail(&refused), refused.run_id(), refused.host_missing()),
            "the premise: the failure, the run and the host agree"
        );
        assert_ne!(
            witnessed.agent_running(),
            refused.agent_running(),
            "the premise: only one of them knows the agent ended"
        );
        assert!(listed_status(&witnessed) != listed_status(&refused));
    }

    /// Why: a restarted supervisor lists a direct agent as Unknown until its
    /// runtime has read the host, and the helm keeps the status it had
    /// cached meanwhile. If the runtime then refuses the host for good, the
    /// row's word is still Unknown but now means it, and only a new listing
    /// tells the helm to drop the cached `Exited` (R-PR742). Without a hint
    /// for it the app would offer the refused Delete until the next backstop
    /// poll (R-MQYER).
    ///
    /// Specified: a runtime still connecting and one that refused its host
    /// for good, neither with a core, compare as different although both
    /// read Unknown, identify no run and cannot tell whether an agent runs.
    #[test]
    fn a_permanent_refusal_alone_changes_the_listing() {
        let without_core = |link: Link| DirectStatus {
            link,
            core: None,
            refused_before: false,
        };
        let connecting = without_core(Link::Connecting);
        let refused = without_core(Link::Unavailable {
            retry_refusal: None,
            reason: "the host cannot be used".into(),
            stopped: Some(Stopped::Unusable),
            run_id: None,
        });
        for status in [&connecting, &refused] {
            assert_eq!(
                (
                    status.session_status(),
                    status.run_id(),
                    status.agent_running(),
                    status.host_missing()
                ),
                (SessionStatus::Unknown, None, None, false),
                "the premise: only the refusal differs, {:?}",
                status.link
            );
        }
        assert!(listed_status(&connecting) != listed_status(&refused));
    }

    /// Why: a runtime that loses its host, or finds it unusable, keeps the
    /// core it served, so everything the listing shows of that core stays
    /// the same; unless the link itself changes what is listed, connected
    /// helms are not hinted (R-MQYER) and keep showing the agent as idle
    /// until the next backstop poll.
    ///
    /// Specified: the same idle core under a connected link and under an
    /// unavailable one compares as different.
    #[test]
    fn losing_the_host_alone_changes_the_listing() {
        let core = CoreStatus {
            run_id: None,
            phase: DriverPhase::Ready,
            turn: None,
            compacting: false,
            waiting: false,
            exit: None,
            error: None,
            last_activity_ms: 0,
            conversation: None,
            yolo_latched: false,
            permission_summary: None,
            ended_before_opening: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
        };
        let connected = DirectStatus {
            link: Link::Connected,
            core: Some(core.clone()),
            refused_before: false,
        };
        let lost = DirectStatus {
            link: Link::Unavailable {
                retry_refusal: None,
                reason: "the host cannot be reached".into(),
                stopped: None,
                run_id: None,
            },
            core: Some(core),
            refused_before: false,
        };
        assert!(listed_status(&connected) != listed_status(&lost));
    }
}

#[cfg(test)]
mod stop_ordering_tests {
    use super::super::tests::{StateDir, dummy_exe, entry_with};
    use super::super::{SessionEntry, Supervisor};
    use crate::direct_agent::runtime::{KnownRun, Link};
    use crate::direct_agent::{DirectAgentHandle, DirectStatus};
    use crate::store::LastOutcome;
    use std::sync::Arc;
    use std::sync::atomic::Ordering;

    /// Which of the two paths that republish a session's runtime after a
    /// failed Restart or Delete a case drives.
    #[derive(Debug, Clone, Copy)]
    enum Republish {
        /// `reopen_previous_runtime`: a fresh runtime on the previous host.
        Previous,
        /// `publish_ambiguous_direct_restart`: a runtime on the new host a
        /// failed Restart could not confirm ended.
        Ambiguous,
    }

    /// Why: an orderly stop sets `stopping` under the session map's lock and
    /// then closes every runtime the map holds (R-4TAK1). Both republish
    /// paths used to check `stopping` and start their runtime before taking
    /// that lock, so a stop beginning in between closed the map without the
    /// new runtime, which was then published and left running past the stop.
    ///
    /// Specified: while the test holds the session map's lock, each path is
    /// started and allowed to run until it waits on that lock; the test then
    /// sets `stopping`, as the stop does under that lock, and releases it.
    /// The republished entry has no runtime.
    ///
    /// The single-threaded runtime is the premise that the path really runs
    /// up to its lock wait before `stopping` is set: each `yield_now` hands
    /// the thread to the spawned task, which a multi-threaded runtime would
    /// not guarantee, and a path that had not run yet would see the flag
    /// either way.
    #[farhelm_testtrace::test(flavor = "current_thread")]
    async fn a_runtime_republished_as_the_stop_begins_is_not_started() {
        for path in [Republish::Previous, Republish::Ambiguous] {
            let state = StateDir::new();
            let sup = Supervisor::new_with_exe(state.path(), dummy_exe())
                .await
                .expect("supervisor");
            let old = DirectAgentHandle::reporting(DirectStatus {
                link: Link::Connected,
                core: None,
                refused_before: false,
            });
            let mut entry = entry_with(None, LastOutcome::Running);
            entry.direct = Some(old);
            let entry: Arc<SessionEntry> = Arc::new(entry);
            sup.sessions
                .lock()
                .await
                .insert("s1".to_string(), Arc::clone(&entry));
            let socket = state.path().join("agents").join("abcdefgh");

            let held = sup.sessions.lock().await;
            let task = tokio::spawn({
                let sup = Arc::clone(&sup);
                let entry = Arc::clone(&entry);
                async move {
                    match path {
                        Republish::Previous => sup.reopen_previous_runtime(&entry, None).await,
                        Republish::Ambiguous => {
                            let launch = entry.info.launch.clone();
                            sup.publish_ambiguous_direct_restart(
                                &entry,
                                &launch,
                                2,
                                None,
                                Some(&socket),
                                KnownRun::default(),
                            )
                            .await;
                        }
                    }
                }
            });
            // On this single-threaded test runtime, each yield lets the
            // spawned path run until it waits on the lock held above; the
            // fixed paths wait before deciding anything.
            for _ in 0..8 {
                tokio::task::yield_now().await;
            }
            // Sanity only: neither the fixed nor the broken path can finish
            // while the lock is held, since both insert under it.
            assert!(
                !task.is_finished(),
                "{path:?}: it cannot finish under the lock"
            );
            sup.stopping.store(true, Ordering::SeqCst);
            drop(held);
            task.await.expect("the republish task");

            let published = sup.sessions.lock().await["s1"].clone();
            assert!(
                published.direct.is_none(),
                "{path:?}: no runtime is started once the stop has begun"
            );
        }
    }
}
