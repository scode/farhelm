//! A session's hosts as Delete sees them: which terminal hosts and agent
//! hosts are the session's, the roots their programs give the process
//! sweep, what Delete's guard must count, and ending every one of them once
//! the sweep is done.
//!
//! A single tab's Close shares the check of one recorded host and its
//! end. [`RecordFor`] limits that check to the tab (R-W9XEF).
//! An in-place Replace of a lost agent uses [`ReplacementHosts`] to keep
//! Delete's checks and shutdown connections while excluding every tab.
//!
//! A host outlives its program (it keeps the final screen until it is shut
//! down, the plan's D-17) and carries no session marker, so neither the
//! marker sweep nor the end of the session's processes ends it. Delete is
//! the one verb that ends a session for good, so it ends the hosts on
//! purpose (the inventory's top risk 7).
//!
//! # Which hosts
//!
//! Delete acts only on what the session itself records, never on a scan of
//! the socket directory (a host found there could be anyone's, and telling
//! whose takes machinery a record makes unnecessary):
//!
//! - **The agent's runtime** (`SessionEntry::terminal`). The caller roots the sweep at its child as pinned
//!   at adoption (`hosts::HostStatus::pinned_child_root`) and hands the
//!   runtime to [`SessionHosts::end`].
//! - **The tab runtimes**: the session's tabs in terminal hosts
//!   (`SessionCells::host_tabs`), handed to [`Supervisor::session_hosts`]
//!   beside the agent's terminal and held in the result: their children are
//!   sweep roots as pinned at adoption, their tags' scopes are named, the
//!   guard counts the ones whose shell runs as open tabs (and one that cannot
//!   be read as "cannot tell"), and [`SessionHosts::end`] ends them by the
//!   agent runtime's path. A startup placeholder, the agent's or a tab's
//!   (`hosts::HostTerminal::is_startup_placeholder`, for a host a restarted
//!   supervisor could not adopt), is no runtime: it holds no connection and
//!   adopted no process, so its socket is settled from the session's launch
//!   record like the rest. A handle left by a failed re-adoption holds no
//!   connection either, but it kept the process its runtime adopted, so it
//!   counts as that runtime here: its record is not settled, whatever serves
//!   its socket now is not looked at, and only the adopted process is ended
//!   (R-MARCS, R-FYA95). A runtime left unavailable with no known process
//!   needs a new connection to verify the session tag before Delete can
//!   proceed. Only that connection can end its host (R-1THJK).
//!   A startup placeholder no record names has nothing but
//!   its host's tag to tie the socket to the session: a host there whose
//!   tag names the session is taken as a recorded one of the session
//!   would be, a socket nothing serves is gone, and anything else (another
//!   tag, an unreadable tag, a busy, wedged or silent process, a path that
//!   is not a host socket) refuses and keeps the session without
//!   signalling anything, since a process that merely names the socket on
//!   its command line is not shown to be the session's.
//! - **The session's launch records** (R-RDTSP, `service::core::host_launch`,
//!   and R-WBJ5C, `service::core::host_tabs`),
//!   written before every host start the supervisor makes for the session.
//!   Each one no runtime holds (an agent
//!   host of a session with no terminal right now, an earlier generation's
//!   host left by a crash, a start a crashed supervisor left half done, a tab
//!   host a restarted supervisor could not adopt) is settled the way a
//!   retried create settles its own ([`Supervisor::settle_launch_record`]):
//!   its recorded first stage is fenced first, so that nothing can start a
//!   host there once Delete has looked, and then its socket is looked at.
//!
//! What a record's socket holds decides what Delete does with it:
//!
//! - **nothing** (and no process names it): nothing to end; a socket file a
//!   killed host left is removed, judged gone again first;
//! - **a host whose tag names this session**: the guard counts a
//!   tab-role host whose shell runs as an open tab (R-FECXS). Leftover
//!   agent runs need no further consent, but an unconfirmed launch is
//!   still protected (R-9BG71, R-QNMRT). The checked connection pins the child as a
//!   sweep root and carries the shutdown request;
//! - **a host whose tag names anything else**: Delete refuses and keeps the
//!   session, touching nothing (this session's record names a socket now
//!   serving someone else's host, which only a person can sort out);
//! - **something that does not answer usefully** (stopped, wedged, busy,
//!   another protocol, a tag this build cannot read) but whose process is
//!   known (the connection's peer credentials, or the process naming the
//!   socket): an unconditional Delete ends that process after the sweep
//!   with the verified signal, without connecting again. A guarded Delete
//!   does the same only for a tab record when the warning covered the tabs
//!   (R-9BG71, R-JTD92). The record tells us which terminal was started
//!   there even if the tag can't. An unreadable host gives no sweep root,
//!   so its program is reached by the marker sweep, the scope kill and its
//!   hangup. The exception is a runtime that pinned the child but no host
//!   process, because the platform named no peer: its handle is a startup
//!   placeholder once a retry failed, and still gives that child as a root.
//!   A valid `Info` with an unreadable tag still needs the verified
//!   signal. A replacement can answer at that socket, but a signal also
//!   checks the process's start identity and exact `--socket` argument
//!   (R-BY6RJ);
//! - **anything else** (no process known or a first stage that could not be
//!   fenced): Delete refuses and keeps the session.
//!
//! A record that cannot be read or decoded gives us no socket to check.
//! Report it separately, after checking everything else. Only force-delete
//! skips these files and their unnamed placeholders. It always runs the
//! marker sweep, but a process we could not identify may survive (R-M9NRD).
//!
//! # Ending them
//!
//! [`SessionHosts::end`] ends every host of the session at once: the
//! agent's runtime and the tab runtimes the way a failed create ends its own
//! host
//! (`Supervisor::end_launch_host`: its `Shutdown`, else the verified signal
//! to the process the runtime adopted, never whatever serves the socket
//! now, so a process renamed over the socket is left alone while the host
//! it replaced is still ended), the others as above, and then the socket
//! file a signal leaves is removed. Settling the records (every record at
//! once) gets [`DELETE_HOST_END_BUDGET`], and ending the hosts gets another
//! such budget of its own, counted from when the ending starts, so that the
//! sweep and the rest of the teardown between the two count against
//! neither; a record not settled, or a host not confirmed ended, within its
//! budget or at all, keeps the session (and its launch records) for a
//! retry. Only unreadable records skipped with explicit permission fall
//! outside that accounting.
//!
//! What keeps a session undeletable until a person deals with it: a
//! refused socket directory (R-9K9QQ);
//! a recorded socket no runtime holds (in
//! the sense above, R-MARCS) serving another terminal's host; a recorded host whose process is not known, whose
//! command line the verified signal rejects (it does not end with
//! `--socket` and this socket's path), or that survives SIGKILL; a
//! recorded host whose child runs but cannot be read to pin it as a root;
//! and a startup placeholder no record names whose socket is served by
//! anything but a host tagged as this session's.
//!
//! # A directly integrated agent's agent hosts
//!
//! A direct agent's launch records (`farhelm launch agent-host 1`,
//! `service::core::direct_agents`) name agent hosts, which speak their own
//! protocol in their own socket directory. They are settled with the
//! terminal records, all at once and within the same budget, before
//! anything is torn down, so that a refusal leaves the session whole (its
//! uploads, container, processes and tabs included):
//!
//! - **the record naming the socket the session's runtime drives**: its
//!   socket directory is checked and its first stage fenced, but the host
//!   is not contacted, since a connection would take it over from the
//!   runtime (R-K6QFQ). The runtime's status is the guard's evidence for
//!   it (`Supervisor::still_alive_for_delete`), the child the runtime
//!   pinned at adoption is its sweep root
//!   (`DirectAgentHandle::pinned_child_root`, taken by the caller), and it
//!   is ended over a new connection once the runtime has closed, after the
//!   sweep;
//! - **every other record**, through the checked lookup a keyed create
//!   retry uses (`direct_agents::look_up_agent_record`): socket directory
//!   check, first stage fenced, then one connection. Nothing serving the
//!   socket is gone; a host whose tag names this session (of any launch
//!   generation) is kept with that connection. No runtime holds its run,
//!   so the user cannot see or reach it, and it never refuses Delete's
//!   consent guard: Delete ends it along with the session (R-9BG71,
//!   R-QNMRT), its child pinned over that connection right after the tag
//!   check, as a sweep root ([`SessionHosts::sweep_roots`] rechecks it),
//!   and shut down over the same connection after the sweep, so a host
//!   bound at the socket since is never the one ended (one found gone
//!   after an unconfirmed shutdown counts as ended);
//! - **something that does not answer usefully** (stopped, wedged, busy,
//!   a broken first `Info`) but whose process is known (the connection's
//!   peer credentials, or the process naming the socket): a guarded
//!   Delete cannot tell whether an earlier run still runs there and
//!   refuses ([`SessionHosts::untold`]), even for a matched failed run.
//!   Only an unconditional one ends that process with the verified signal
//!   after the sweep, without connecting again (R-JTD92). It has no sweep
//!   root: its program is reached by the marker sweep, the scope kill and
//!   the hangup its host's end sends;
//! - **anything else at a recorded socket** refuses, whatever the guard:
//!   a socket directory refused or unreadable (never taken for a
//!   gone host, R-9K9QQ), a first stage that may still run, a socket
//!   another session's runtime drives, a host that does not answer
//!   usefully and whose process is not known, one whose tag is another
//!   session's or cannot be read (never signalled: only that tag would tie
//!   the process to this session, R-EEMBV, R-HADPJ), and one that stops
//!   answering, or says its child runs while the child cannot be read,
//!   before that child is pinned.
//!
//! The host the session's runtime drives is ended once the runtime has
//! closed, over a new connection that checks its tag again; if it no longer
//! answers usefully, with the verified signal to the process the runtime
//! adopted, never whatever serves the socket now (R-FYA95). Every agent
//! host's end, by `Shutdown` or by signal, counts only once its process or
//! its socket is seen gone (R-SCC4F).
//!
//! The agent hosts are ended in their own phase ([`SessionAgentHosts`],
//! split off by [`SessionHosts::take_agent_hosts`]), after the terminal
//! hosts and the runtime's close, with a budget of their own (R-GPRZM).
//!
//! # What keeps the connections Delete holds
//!
//! Between settling a record and [`SessionHosts::end`] (or
//! [`SessionAgentHosts::end`]), Delete holds the connection to each
//! answering host of the session, which owns that host until it is
//! dropped. Nothing else connects to a session's recorded hosts meanwhile:
//! the session's lifecycle claim excludes its own create, Restart and tab
//! operations, re-adoption of a startup placeholder, which takes the same
//! claim (`try_claim`) before it probes the placeholder's socket, and a
//! keyed retry's recovery of an unconfirmed direct launch, which only tries
//! the claim; and the only other code that settles a record (a retried
//! create) settles its own session's. An agent host no runtime holds has no
//! client of its own to displace, and the one a runtime holds is left to
//! that runtime until it closes.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::task::Poll;
use std::time::Duration;

use anyhow::Context as _;
use tracing::{debug, warn};

use super::core::{
    AgentLaunchRecord, AtAgentRecord, AtRecordedSocket, HostTab, LaunchHostRecord, SessionEntry,
    Supervisor, agent_host_tag_refusal, fence_agent_record_start, look_up_agent_record,
};
use crate::direct_agent::DirectAgentHandle;
use crate::direct_agent::runtime::{agent_client_problem, request_cause};
use crate::hosts::agent_client::AgentConnection;
use crate::hosts::stop::{HostOutcome, StopLimits, shut_down, signal};
use crate::hosts::terminal::{Child, ProcessRoot, pin_child};
use crate::hosts::{
    ConnectError, HostConnection, HostName, HostProcess, HostRole, HostTag, HostTerminal, Liveness,
};
use terminal_host::protocol::Info;

/// How long Delete spends settling a session's launch records, all of them
/// together, and then, separately, ending its terminal hosts, all of them
/// together, before it reports the ones not yet settled or confirmed ended
/// and keeps the session. Each budget counts only its own phase: the process
/// sweep, scope, upload and container work between them count against
/// neither, so a slow sweep never cuts the ending short.
///
/// The slowest single end the steps can describe: its runtime's `Shutdown`
/// within the 15 seconds a failed create gives it, then the verified signal
/// to its process (its command line read within one process-table deadline,
/// then SIGTERM's and SIGKILL's graces, 10 seconds), and the removal of the
/// socket file a signal leaves (the refusal window and one process-table
/// walk). Settling one record takes at most its first stage's wait (5
/// seconds) and the verified signal, the stray wait (5 seconds) and a
/// connect. Records and hosts are each handled at once, so each budget
/// bounds the slowest of its phase, not their sum.
pub(crate) const DELETE_HOST_END_BUDGET: Duration = Duration::from_secs(60);

/// What Delete can end when it cannot tell whether a tab's shell runs.
/// A failed run and an ended agent take the same tab check (R-9BG71).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnreadTabs {
    /// An unconditional Delete needs no consent check. Settling a record
    /// still refuses an unknown process (R-JTD92).
    End,
    /// The warning covered the tabs. End the process the runtime adopted,
    /// or for an unheld tab record, the known process at its socket
    /// (R-FECXS, R-JTD92).
    EndKnown,
    /// Refuse: the user was shown no tab, so none may be closed unseen.
    Refuse,
}

impl UnreadTabs {
    /// What `guard` allows, for a guard whose checks run. An unconditional
    /// Delete uses [`Self::End`] after the same host checks.
    pub(crate) fn under(guard: farhelm_proto::DeleteGuard) -> Self {
        if guard.warned_about_tabs() {
            UnreadTabs::EndKnown
        } else {
            UnreadTabs::Refuse
        }
    }

    /// Whether `tab`, found unreadable, keeps the Delete from going ahead.
    fn refuse(self, tab: &HostTab) -> bool {
        match self {
            UnreadTabs::End => false,
            UnreadTabs::EndKnown => tab.host.adopted_process().is_none(),
            UnreadTabs::Refuse => true,
        }
    }
}

/// A hidden live tab needs a fresh Delete. Both kinds of uncertainty
/// can instead be covered by an unconditional warning (R-JTD92).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Untold {
    Live(String),
    Standing(String),
    Retryable(String),
}

/// Delete covers the session. Closing a tab covers only that exact tab,
/// even if a record points at another terminal of the same session (R-W9XEF).
#[derive(Clone, Copy)]
pub(super) enum RecordFor<'a> {
    Session(&'a str),
    Tab(&'a str, &'a str),
}

impl RecordFor<'_> {
    /// A readable tag takes precedence over the record's filename.
    fn accepts(self, tag: &HostTag) -> bool {
        match self {
            Self::Session(id) => tag.session_id == id,
            Self::Tab(id, tab) => super::core::names_tab(tag, id, tab),
        }
    }
}

/// One recorded host of the session that no runtime holds, as settling its
/// record found it.
#[derive(Debug)]
pub(super) enum RecordedHost {
    /// Nothing serves the socket; a file a killed host left may remain.
    Gone { socket: PathBuf },
    /// A host whose tag names this session, with the connection that owns
    /// it (boxed, being much the largest variant) and its `Info` from that
    /// connection.
    Ours {
        socket: PathBuf,
        connection: Box<HostConnection>,
        tag: HostTag,
        info: Info,
    },
    /// Something that did not answer usefully, and the process serving the
    /// socket, which the verified signal may end.
    Unreadable {
        /// From the launch record's name. `None` for an agent launch,
        /// which consent to close tabs never covers (R-9BG71).
        tab_id: Option<String>,
        socket: PathBuf,
        peer: HostProcess,
        /// A short cause for hidden tabs, where we don't display the
        /// socket or a diagnostic supplied by the other end.
        problem: Option<&'static str>,
        why: String,
    },
}

impl RecordedHost {
    /// Keep the identity checked before the sweep through to the end
    /// (R-W9XEF, R-JTD92). A new connection could reach a different host.
    pub(super) async fn end(self, sup: &Supervisor) -> Result<(), String> {
        let limits = StopLimits::default();
        let (socket, outcome) = match self {
            Self::Gone { socket } => {
                sup.remove_ended_socket(&socket).await;
                return Ok(());
            }
            Self::Ours {
                socket, connection, ..
            } => {
                let outcome = shut_down(*connection, &socket, limits).await;
                (socket, outcome)
            }
            Self::Unreadable {
                socket, peer, why, ..
            } => {
                let outcome = signal(&peer, &socket, &why, limits.client).await;
                (socket, outcome)
            }
        };
        confirmed(sup, &socket, outcome).await
    }

    /// The socket this host was found at.
    fn socket(&self) -> &std::path::Path {
        match self {
            RecordedHost::Gone { socket }
            | RecordedHost::Ours { socket, .. }
            | RecordedHost::Unreadable { socket, .. } => socket,
        }
    }
}

/// One direct agent host the runtime or a launch record names (module
/// docs, "A directly integrated agent's agent hosts"). Unreadable
/// records are kept separately. A first stage that could not be fenced, a
/// refused socket directory, a host that does not answer usefully whose
/// process is not known, and one whose tag is not the session's all fail
/// the preflight instead.
#[derive(Debug)]
enum RecordedAgentHost {
    /// The host the session's own runtime drives. Never contacted before
    /// teardown, since a connection would take the host over from the
    /// runtime (R-K6QFQ): the runtime's status is the preflight's evidence
    /// for it, and it is ended over a new connection once the runtime has
    /// closed. `adopted` is the host process the runtime adopted after
    /// checking its tag (`None` if it never did), which the verified
    /// signal ends if that connection finds the host no longer answering.
    Held {
        socket: PathBuf,
        adopted: Option<HostProcess>,
    },
    /// Something serves the socket but did not answer usefully, and its
    /// process, `peer`, is known; `why` says what the connection met.
    /// Whether an earlier run of the agent still runs there cannot be told,
    /// so every guarded Delete refuses ([`SessionHosts::untold`],
    /// [`SessionHosts::unreadable_agent_host`]); only an unconditional one
    /// ends `peer` with the verified signal after the sweep (R-JTD92).
    Unreadable {
        socket: PathBuf,
        peer: HostProcess,
        why: String,
    },
    /// Nothing serves the socket; a file a killed host left may remain.
    Gone { socket: PathBuf },
    /// A host whose tag names this session, with the connection its tag
    /// was read on, which owns the host until it is shut down over it or
    /// dropped, and its child as pinned over it right after the tag was
    /// checked (`None` once the host had reaped it). Whether that child
    /// still runs decides nothing for Delete's guard (R-9BG71); the pin is
    /// for the sweep.
    ///
    /// The child is pinned in the preflight rather than when the sweep
    /// takes its roots so that a host dying in between (whose ending
    /// counts as done once a fresh look finds it gone) still leaves its
    /// child's identity behind: a child that ignored the hangup is then
    /// reaped from it, and the Delete is not failed by a connection that
    /// broke after its check (R-QNMRT, R-KQHJK).
    Ours {
        socket: PathBuf,
        connection: Box<AgentConnection>,
        /// Delete accepts every role in this session. Replace also needs
        /// the role and agent ID from the answer that established ownership.
        tag: Vec<u8>,
        child: Option<ProcessRoot>,
    },
}

/// The agent hosts a Delete ends once its runtime is closed, split off
/// [`SessionHosts`] by [`SessionHosts::take_agent_hosts`] so that ending
/// them gets its own budget after the terminal hosts' (R-GPRZM). Dropping
/// one leaves every host as it was.
#[derive(Debug, Default)]
pub(crate) struct SessionAgentHosts {
    session_id: String,
    hosts: Vec<RecordedAgentHost>,
}

/// The hosts of one session that no runtime in this supervisor holds, as
/// settling the session's launch records found them (module docs), and the
/// agent hosts its direct agent's launch records name. The agent terminal's
/// runtime, when it has one, is not in here: the caller passes it to
/// [`Self::end`].
///
/// Holding one holds the connection to each answering host of the
/// session, which owns that host until this is dropped (which leaves the
/// hosts as they were) or [`Self::end`] or [`SessionAgentHosts::end`]
/// consumes it.
#[derive(Debug)]
pub(crate) struct SessionHosts {
    /// A main terminal settled by a fresh tag rather than by its record.
    unrecorded_main_running: bool,
    /// These paths block teardown until a force-delete explicitly covers them.
    pub(super) damaged: Vec<PathBuf>,
    session_id: String,
    hosts: Vec<RecordedHost>,
    /// The agent hosts the session's direct-agent launch records name,
    /// every one checked before teardown (R-QNMRT).
    agent_hosts: Vec<RecordedAgentHost>,
    /// The session's tab runtimes, whose records were left to them, as the
    /// agent's runtime's is. A handle a failed re-adoption left is here too:
    /// it kept the process its runtime adopted, and that is what
    /// [`Self::end`] ends.
    tabs: Vec<HostTab>,
    /// The session's tabs that are startup placeholders
    /// ([`HostTerminal::is_startup_placeholder`]), whose hosts were settled
    /// into `hosts` from their records. Their ids tell [`Self::untold`]
    /// which records have a tab on screen. Also kept for their containment
    /// selection ([`Self::add_tab_scopes`]), and for the child root of a tab
    /// whose runtime pinned its child but never learned its host process
    /// ([`Self::sweep_roots`]).
    placeholder_tabs: Vec<HostTab>,
    /// The budget [`Self::end`] gets for ending the hosts, counted from
    /// when it starts: the same length as settling's own, which it does not
    /// share, so that the sweep and the rest of the teardown between the
    /// two are never charged to either.
    budget: Duration,
}

/// All pinned host children seed Delete's process sweep: `agents` holds the
/// agent programs (a terminal host's, a direct agent's agent host's, and
/// the runtime's pinned child the caller adds), `tabs` the tab shells, which
/// also get a shell hangup.
#[derive(Default)]
pub(super) struct HostSweepRoots {
    pub(super) agents: Vec<ProcessRoot>,
    pub(super) tabs: Vec<ProcessRoot>,
}

/// The supervisor cannot tell whether this session has its own sandbox
/// or container. Name both recoveries only where the app can offer one.
pub(super) const DELETE_RECOVERY: &str = "Delete removes the session and its Farhelm history. \
    If you delete this session on its own in the Farhelm app, the app may ask you to confirm deletion anyway. \
    Removing a whole sandbox or container deletes all its sessions, their Farhelm history and all its files. \
    If this session runs in its own sandbox or container, you can delete that sandbox or container from Hosts instead.";

/// Delete, Restart and Close all need the path. Only a boot-tagged name
/// lets startup clear a record without being able to read it (R-CKFZJ).
pub(super) fn damaged_record_message(path: &std::path::Path, recovery: bool) -> String {
    if path.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
        return record_directory_message(path);
    }
    let mut message = format!(
        "Farhelm can't read the saved launch record {}, so it can't tell whether what it started \
         is still running. If a newer Farhelm wrote it, update Farhelm on this machine.",
        path.display()
    );
    if recovery {
        message.push(' ');
        message.push_str(DELETE_RECOVERY);
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(crate::launch::record_boot_tag)
            .is_some()
            // Startup only clears regular files. In particular, a
            // symlink with a boot tag survives the reboot.
            && path.symlink_metadata().is_ok_and(|meta| meta.is_file())
        {
            message.push_str(
                " Rebooting the host clears this record, except for sessions in containers.",
            );
        }
    }
    message
}

/// Force can unlink a damaged file, but it cannot remove a directory.
/// Preserve anything the user might have stored there.
fn record_directory_message(path: &std::path::Path) -> String {
    format!(
        "The saved launch record at {} is a folder. Move the folder aside on this machine, then try again.",
        path.display()
    )
}

/// The launch's own format determines which directory its socket is in
/// (R-M9NRD). A single session can have records in both formats.
#[derive(Debug)]
pub(super) enum SessionRecord {
    Terminal(LaunchHostRecord),
    Agent(AgentLaunchRecord),
}

/// Decode the same bytes whose header chose the format. Only a missing
/// file gives `None`. Neither a missing file nor a read or decode error
/// tells us whether the launch left a host running.
pub(super) async fn read_session_record(
    path: &std::path::Path,
) -> anyhow::Result<Option<SessionRecord>> {
    let text = match tokio::fs::read_to_string(path).await {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error)
                .with_context(|| format!("reading the launch record {}", path.display()));
        }
    };
    let record = if AgentLaunchRecord::is_agent_record(&text) {
        AgentLaunchRecord::decode(&text)
            .map(SessionRecord::Agent)
            .map_err(|why| anyhow::anyhow!("the agent launch record {}: {why}", path.display()))?
    } else {
        LaunchHostRecord::decode(&text)
            .map(SessionRecord::Terminal)
            .map_err(|why| anyhow::anyhow!("the launch host record {}: {why}", path.display()))?
    };
    Ok(Some(record))
}

/// A complete listing is required even for force-delete. Only individual
/// files we cannot read or decode may be skipped (R-M9NRD).
#[derive(Default)]
pub(super) struct DeleteRecords {
    terminals: Vec<(PathBuf, LaunchHostRecord)>,
    agents: Vec<(PathBuf, AgentLaunchRecord)>,
    pub(super) damaged: Vec<PathBuf>,
}

/// One complete listing supplies both the hosts to settle and the numbers a
/// replacement must avoid. A failed start can leave only a status or spec.
#[derive(Clone, Default)]
pub(super) struct LaunchFiles {
    pub(super) records: Vec<PathBuf>,
    pub(super) highest: Option<i64>,
    /// A profile can outlive its host record if unlinking it failed.
    pub(super) has_profile_record: bool,
}

/// A launch has just one record. Even unconditional consent can't
/// account for a second terminal at that number.
pub(super) const DUPLICATE_TERMINALS: &str = "Farhelm found two terminals for the same launch. Check the session before trying Replace again.";

/// Everything a lost agent left for the caller to sweep, and the checked
/// connections to end afterwards. Include even a dead host's launch number
/// because it may still have a live scope. The caller checks the chat
/// runtime's pin at close and adds any pin left over from a failed Create.
pub(super) struct ReplacementHosts {
    /// A lost runtime can belong to an ended run. Keep what preflight
    /// found independently, so that exit can't authorize ending a silent
    /// host or a different agent in a restored session.
    needs_unknown_consent: bool,
    pub(super) roots: Vec<ProcessRoot>,
    pub(super) generations: Vec<i64>,
    pub(super) highest: Option<i64>,
    records: Vec<PathBuf>,
    hosts: SessionHosts,
    allow_other_agent: bool,
}

/// Only an agent may be stopped. An agent requesting the replacement
/// also needs the current and later launches to agree with the row,
/// even if the program already exited. The two host kinds can't belong
/// to the same agent, even on old tags with no agent ID.
#[derive(Clone, Copy)]
struct ReplacementTarget<'a> {
    entry: &'a SessionEntry,
    allow_other_agent: bool,
}

/// A lost agent can have just a placeholder and no readable record.
pub(super) fn replacement_conflict(
    path: Option<&std::path::Path>,
    why: String,
) -> super::core::RequestError {
    let source = match path {
        Some(path) => format!("The launch record at {}", path.display()),
        None => "This session's saved terminal address".into(),
    };
    super::core::RequestError::new(
        farhelm_proto::ErrorKind::Conflict,
        format!("No agent was replaced. {source} points to {why}"),
    )
}

impl ReplacementTarget<'_> {
    /// A backup can predate a change of agent. An earlier launch is
    /// a leftover even when the agent has changed since.
    fn other_agent(self, role: &HostRole, chat: bool) -> bool {
        matches!(role, HostRole::Agent { generation, .. } if *generation >= self.entry.generation)
            && (chat != super::core::runs_direct(self.entry.info.agent_kind)
                || !role.is_agent_instance(self.entry.agent_instance.as_deref()))
    }

    /// A silent host gives us only the launch record. A change of
    /// kind implies a change of agent. A later launch of the same
    /// kind could also belong to a new agent. Losing the connection
    /// to the confirmed launch itself is still allowed (R-FWBYQ).
    fn check_unreadable(self, path: &std::path::Path, chat: bool) -> anyhow::Result<()> {
        if self.allow_other_agent {
            return Ok(());
        }
        let generation = recorded_generation(path)
            .ok_or_else(|| anyhow::anyhow!(damaged_record_message(path, true)))?;
        if generation > self.entry.generation
            || (generation == self.entry.generation
                && chat != super::core::runs_direct(self.entry.info.agent_kind))
        {
            anyhow::bail!(
                "Only the app can replace this session because another agent may have used it."
            );
        }
        Ok(())
    }

    /// Return the launch to sweep. A restored database can be older than
    /// the launch the host reports, even if only the socket survived.
    fn check(self, role: &HostRole, chat: bool) -> anyhow::Result<i64> {
        let HostRole::Agent { generation, .. } = role else {
            anyhow::bail!("The saved agent address belongs to a terminal tab.");
        };
        if !self.allow_other_agent && self.other_agent(role, chat) {
            anyhow::bail!(
                "Only the app can replace this session because another agent has used it."
            );
        }
        Ok(*generation)
    }

    /// A failed runtime shutdown without a known process needs a fresh
    /// tag. Delete can end a tab at that socket. Replace must leave it
    /// alone, so keep the checked connection until shutdown (R-1THJK).
    async fn end_terminal(self, sup: &Supervisor, host: &HostTerminal) -> anyhow::Result<()> {
        let result = sup.end_runtime_host(host, host.socket()).await;
        if result.is_ok() || host.adopted_process().is_some() {
            return result.map_err(anyhow::Error::msg);
        }
        let socket = sup.placeholder_socket(host)?;
        crate::hosts::existing_hosts_dir(&std::path::absolute(&sup.state_dir)?)?;
        let checked = settle_by_tag(
            &self.entry.info.id,
            socket,
            Some("the main terminal cannot be read"),
        )
        .await?;
        if let RecordedHost::Ours { tag, .. } = &checked {
            self.check(&tag.role, false)?;
        }
        checked.end(sup).await.map_err(anyhow::Error::msg)
    }
}

/// A launch number survives in the file name even when the host
/// can't tell us which agent it ran. Tab records have no such number.
fn recorded_generation(path: &std::path::Path) -> Option<i64> {
    match crate::launch::parse_launch_file_name(path.file_name()?.to_str()?)?.1 {
        crate::launch::LaunchFileOf::Launch(generation) => Some(generation),
        crate::launch::LaunchFileOf::Tab(_) => None,
    }
}

impl ReplacementHosts {
    /// Preflight must tell an app that it found another agent, even
    /// without permission to end it. Apply that permission here and
    /// keep the restriction for any new connection during shutdown.
    pub(super) fn check_consent(&mut self, allow_unknown: bool) -> bool {
        self.allow_other_agent &= allow_unknown;
        allow_unknown || !self.needs_unknown_consent
    }

    /// Preflight includes the runtime even when no launch record names
    /// it. When settling only a chat's spare hosts, the runtime belongs
    /// to the ordinary stop and stays available for undo.
    pub(super) fn exclude_chat_runtime(&mut self) {
        self.hosts
            .agent_hosts
            .retain(|host| !matches!(host, RecordedAgentHost::Held { .. }));
    }

    /// Call only after confirming the sweep and closing the chat runtime.
    /// Keep all records on an unconfirmed end so a retry can find every
    /// host again, even one that didn't answer at preflight.
    pub(super) async fn end(
        mut self,
        sup: &Supervisor,
        entry: &SessionEntry,
    ) -> anyhow::Result<()> {
        let chats = self.hosts.take_agent_hosts();
        let target = ReplacementTarget {
            entry,
            allow_other_agent: self.allow_other_agent,
        };
        self.hosts
            .end_checked(sup, entry.terminal.clone(), Some(target))
            .await
            .map_err(anyhow::Error::msg)?;
        chats
            .end_checked(sup, sup.timeouts.delete_host_end, true, Some(target))
            .await
            .map_err(anyhow::Error::msg)?;
        super::core::retire_gone_launch_records(self.records).await;
        Ok(())
    }
}

impl Supervisor {
    /// Apply unconditional Delete's checks to the agent alone. A terminal
    /// discovered without a record still needs its own tag check. Use the
    /// caller's listing so a retry through this path after a failed history
    /// read covers exactly the launches we were trying to recover.
    pub(super) async fn replacement_hosts(
        &self,
        entry: &SessionEntry,
        mut files: LaunchFiles,
        allow_other_agent: bool,
    ) -> anyhow::Result<ReplacementHosts> {
        use super::core::DeleteMode;
        let mut generations = Vec::new();
        files.records.retain(|path| {
            if let Some(generation) = recorded_generation(path) {
                generations.push(generation);
                true
            } else {
                false
            }
        });
        let mode = if allow_other_agent {
            DeleteMode::Ordinary
        } else {
            DeleteMode::AgentReplace
        };
        let target = ReplacementTarget {
            entry,
            allow_other_agent,
        };
        let mut hosts = self
            .check_selected_hosts(
                &entry.info.id,
                entry.terminal.as_ref(),
                entry.direct.as_ref(),
                Vec::new(),
                self.timeouts.delete_host_end,
                mode,
                &mut None,
                Some((files.records.clone(), target)),
            )
            .await?;

        // The launch numbers used to select scopes below can repeat.
        // Check terminal tags separately before deduplicating them. A
        // placeholder can lead us to an otherwise unrecorded terminal.
        let mut terminals = std::collections::HashMap::new();
        let mut needs_unknown_consent = false;
        if let Some(host) = &entry.terminal
            && let Some(tag) = host.tag()
        {
            let generation = target.check(&tag.role, false)?;
            needs_unknown_consent |= target.other_agent(&tag.role, false);
            terminals.insert(generation, host.socket().file_name());
            generations.push(generation);
        }
        for host in &hosts.hosts {
            needs_unknown_consent |= matches!(host, RecordedHost::Unreadable { .. });
            if let RecordedHost::Ours { tag, socket, .. } = host {
                needs_unknown_consent |= target.other_agent(&tag.role, false);
                let generation = target.check(&tag.role, false)?;
                let name = socket.file_name();
                anyhow::ensure!(
                    terminals
                        .insert(generation, name)
                        .is_none_or(|other| other == name),
                    DUPLICATE_TERMINALS
                );
                generations.push(generation);
            }
        }
        for host in &hosts.agent_hosts {
            needs_unknown_consent |= matches!(host, RecordedAgentHost::Unreadable { .. });
            if let RecordedAgentHost::Ours { tag, .. } = host {
                let tag = HostTag::decode(tag).map_err(|why| anyhow::anyhow!("{why}"))?;
                needs_unknown_consent |= target.other_agent(&tag.role, true);
                generations.push(target.check(&tag.role, true)?);
            }
        }
        // No tab records or handles participated, and every readable tag
        // passed the role check. Only agent roots can come back here.
        let mut roots = hosts
            .checked_roots(UnreadTabs::End, "replacing the agent")
            .await?
            .agents;
        if let Some(host) = &entry.terminal {
            // A runtime may have lost its host during settlement. A
            // startup placeholder was already checked by record or tag.
            let status = host.status();
            needs_unknown_consent |= matches!(status.liveness, Liveness::Unavailable { .. })
                && !host.is_startup_placeholder()
                && !hosts.checked_by_tag(host);
            if matches!(status.liveness, Liveness::Unavailable { peer: None, .. })
                && !host.is_startup_placeholder()
                && host.adopted_process().is_none()
                && !hosts.checked_by_tag(host)
            {
                anyhow::bail!("The main terminal can't be read and its process is not known.");
            }
            roots.extend(status.pinned_child_root().map_err(anyhow::Error::msg)?);
        }
        if let Some(path) = hosts.damaged.first() {
            anyhow::bail!(damaged_record_message(path, true));
        }
        generations.sort_unstable();
        generations.dedup();
        Ok(ReplacementHosts {
            needs_unknown_consent,
            roots,
            highest: files.highest.max(generations.last().copied()),
            generations,
            records: files.records,
            hosts,
            allow_other_agent,
        })
    }

    /// Read without fencing a first stage or contacting a host. When the
    /// launch is unconfirmed, even fencing it can stop the very program
    /// the user hasn't agreed to stop (R-MARCS, R-SBZ3E).
    pub(super) async fn delete_records(&self, id: &str) -> anyhow::Result<DeleteRecords> {
        let state = std::path::absolute(&self.state_dir)?;
        crate::hosts::existing_hosts_dir(&state)?;
        crate::hosts::existing_agents_dir(&state)?;
        self.read_delete_records(id).await
    }

    /// On a normal Delete only the sockets still to be contacted need
    /// directory checks. The read-only preflight above cannot settle
    /// any of them and checks both directories (R-JTD92).
    async fn read_delete_records(&self, id: &str) -> anyhow::Result<DeleteRecords> {
        Self::read_host_records(self.launch_records_of(id).await?).await
    }

    /// Require a regular file even when the caller has already read the
    /// directory for another purpose. Replace passes only agent records.
    async fn read_host_records(paths: Vec<PathBuf>) -> anyhow::Result<DeleteRecords> {
        let mut records = DeleteRecords::default();
        for path in paths {
            // Never follow a symlink or wait on a FIFO. Force can
            // unlink either one, but removing a directory would require
            // a different operation, outside Delete's authority.
            match tokio::fs::symlink_metadata(&path).await {
                Ok(meta) if meta.is_dir() => anyhow::bail!(record_directory_message(&path)),
                Ok(meta) if meta.is_file() => {}
                Ok(_) => {
                    records.damaged.push(path);
                    continue;
                }
                Err(error) => {
                    warn!(record = %path.display(), %error, "cannot check launch record");
                    records.damaged.push(path);
                    continue;
                }
            }
            // Delete saw this file in the listing. Losing it before we
            // could read it leaves the same uncertainty as a bad record.
            match read_session_record(&path)
                .await
                .and_then(|record| record.context("launch record disappeared"))
            {
                Ok(SessionRecord::Agent(record)) => records.agents.push((path, record)),
                Ok(SessionRecord::Terminal(record)) => records.terminals.push((path, record)),
                Err(error) => {
                    warn!(record = %path.display(), error = %format!("{error:#}"), "unreadable launch record");
                    records.damaged.push(path);
                }
            }
        }
        Ok(records)
    }

    /// Teardown without a guard needs only the checked connections.
    /// Delete's guard also needs what the main host told us on refusal.
    pub(crate) async fn session_hosts(
        &self,
        session_id: &str,
        agent: Option<&HostTerminal>,
        direct: Option<&DirectAgentHandle>,
        tabs: Vec<HostTab>,
        budget: Duration,
        mode: super::core::DeleteMode,
    ) -> anyhow::Result<SessionHosts> {
        self.check_session_hosts(session_id, agent, direct, tabs, budget, mode, &mut None)
            .await
    }

    /// Settle every launch record of `session_id` whose socket no runtime
    /// here holds (module docs, "Which hosts"): neither `agent`'s, when the
    /// session's agent terminal is a host runtime, nor one of `tabs`, the
    /// session's tabs in terminal hosts, whose runtimes the result holds.
    ///
    /// A direct agent's launch records are settled here too, all at once
    /// with the terminal ones and within the same budget (module docs, "A
    /// directly integrated agent's agent hosts"), except the one naming the
    /// socket `direct` (the session's runtime, when it has one) drives:
    /// that one's first stage is fenced but its host is left to the runtime.
    ///
    /// Called under the session's lifecycle claim and directory admission,
    /// so nothing starts a host for this session meanwhile. A session with
    /// no launch records costs one directory listing. An error is a refusal
    /// that changed nothing beyond fencing recorded first stages. An
    /// agent's Replace refuses unless every first stage is already gone. Damaged
    /// files are carried to the guard separately so they cannot hide a
    /// blocker no warning can clear, such as a first stage that could not be
    /// fenced, a socket serving another terminal's host, or one that does
    /// not answer and whose process is not known. A refused socket
    /// directory or an unreadable direct-agent tag also refuses.
    ///
    /// A successful answer from the main startup placeholder can disprove
    /// the saved exit even when another record blocks teardown. Return that
    /// evidence separately so the caller can withdraw the exit without
    /// changing which error it reports.
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn check_session_hosts(
        &self,
        session_id: &str,
        agent: Option<&HostTerminal>,
        direct: Option<&DirectAgentHandle>,
        tabs: Vec<HostTab>,
        budget: Duration,
        mode: super::core::DeleteMode,
        observed: &mut Option<PlaceholderAgent>,
    ) -> anyhow::Result<SessionHosts> {
        self.check_selected_hosts(
            session_id, agent, direct, tabs, budget, mode, observed, None,
        )
        .await
    }

    /// Delete passes the tab handles and reads every record. Replace
    /// passes no handles for tabs and supplies only agent record paths.
    /// Keep the lifecycle claim through the sweep and shutdown.
    #[allow(clippy::too_many_arguments)]
    async fn check_selected_hosts(
        &self,
        session_id: &str,
        agent: Option<&HostTerminal>,
        direct: Option<&DirectAgentHandle>,
        tabs: Vec<HostTab>,
        budget: Duration,
        mode: super::core::DeleteMode,
        observed: &mut Option<PlaceholderAgent>,
        replacement: Option<(Vec<PathBuf>, ReplacementTarget<'_>)>,
    ) -> anyhow::Result<SessionHosts> {
        let (agent_paths, target) = replacement.unzip();
        *observed = None;
        let deadline = tokio::time::Instant::now() + budget;
        // A startup placeholder (`HostTerminal::is_startup_placeholder`)
        // holds no connection and adopted no process: its socket is settled
        // from the session's record like any other, so that a recorded first
        // stage is fenced and only a host the record names is ended. One that
        // no record names is settled by its host's tag alone, below. A handle
        // that kept its adopted process after a failed re-adoption holds its
        // socket like a runtime (R-MARCS): settling it would judge whatever
        // serves the socket now, which may be a replacement.
        let (held, placeholder) = match agent {
            Some(host) if host.is_startup_placeholder() => (None, Some(host)),
            Some(host) => (host.socket().file_name().map(ToOwned::to_owned), None),
            None => (None, None),
        };
        // A tab's runtime holds its host as the agent's does; a tab's
        // startup placeholder, like the agent's, is settled from its record.
        let (placeholder_tabs, tabs): (Vec<HostTab>, Vec<HostTab>) = tabs
            .into_iter()
            .partition(|tab| tab.host.is_startup_placeholder());
        let held_tabs: Vec<&std::ffi::OsStr> = tabs
            .iter()
            .filter_map(|tab| tab.host.socket().file_name())
            .collect();
        let DeleteRecords {
            terminals,
            agents: agent_records,
            damaged,
        } = match agent_paths {
            None => self.read_delete_records(session_id).await?,
            Some(paths) => {
                let records = Self::read_host_records(paths).await?;
                // Even a placeholder can name a socket another session
                // holds. Connecting to check its tag would take it over.
                let protected = self.other_terminals(session_id).await;
                for (path, record) in &records.terminals {
                    self.recorded_socket(record)?;
                    self.check_unheld_terminal(
                        &protected,
                        session_id,
                        record.socket.as_str().as_ref(),
                        true,
                        "try again.",
                    )
                    .await
                    .map_err(|why| replacement_conflict(Some(path), why))?;
                }
                if let Some(name) = agent.and_then(|host| host.socket().file_name()) {
                    self.check_unheld_terminal(&protected, session_id, name, true, "try again.")
                        .await
                        .map_err(|why| replacement_conflict(None, why))?;
                }
                records
            }
        };
        if mode == super::core::DeleteMode::AgentReplace {
            // Delete can fence a first stage by signalling it. Check
            // every record before settling any of them, even one whose
            // socket a runtime holds. Settlement uses these same pinned
            // identities, so its fence can only find them already gone.
            for starter in terminals
                .iter()
                .map(|(_, r)| r.starter)
                .chain(agent_records.iter().map(|(_, r)| r.starter))
            {
                if starter.is_running().map_err(anyhow::Error::msg)? {
                    return Err(super::core::RequestError::new(
                        farhelm_proto::ErrorKind::Conflict,
                        "A startup process for the original session is still running.",
                    )
                    .into());
                }
            }
        }
        let mut records = Vec::new();
        for (path, record) in terminals {
            let socket = self.recorded_socket(&record)?;
            let name = socket.file_name();
            if name != held.as_deref() && !name.is_some_and(|name| held_tabs.contains(&name)) {
                records.push((path, record, socket));
            }
        }
        // Only a fresh answer with this session's tag can identify
        // a terminal whose runtime lost the connection and never
        // learned its process (R-1THJK). As for an unrecorded startup
        // placeholder, keep that connection through shutdown. Unlike
        // the placeholder, we know there was a host, and losing its
        // socket alone cannot identify a process we can safely end.
        let mut check_by_tag = Vec::new();
        // A record can become unreadable after reload. The placeholder
        // still names a socket in that case, and even Force must check
        // its tag. A tab born from an unreadable record holds only the
        // record path, which cannot identify a socket (R-DMQQK).
        let named_tabs = placeholder_tabs.iter().filter(|tab| {
            !tab.host_ended
                && !matches!(
                    tab.host.liveness(),
                    Liveness::Unavailable {
                        reason: crate::hosts::Unavailability::UnreadableTabRecord(_),
                        ..
                    }
                )
        });
        for host in placeholder
            .filter(|host| !unnamed_after_damage(host, &damaged))
            .into_iter()
            .chain(named_tabs.map(|tab| &tab.host))
        {
            let socket = self.placeholder_socket(host)?;
            let name = socket.file_name();
            if name != held.as_deref()
                && !name.is_some_and(|name| held_tabs.contains(&name))
                && !records.iter().any(|(_, _, recorded)| *recorded == socket)
                && !check_by_tag.iter().any(|(known, _)| *known == socket)
            {
                check_by_tag.push((socket, None));
            }
        }
        let held_main = agent.map(|host| (host, "the main terminal cannot be read"));
        let open_tabs = tabs
            .iter()
            .filter(|tab| !tab.host_ended)
            .map(|tab| (&tab.host, "a terminal tab cannot be read"));
        for (host, why) in held_main.into_iter().chain(open_tabs) {
            if !host.is_startup_placeholder()
                && host.adopted_process().is_none()
                && matches!(host.liveness(), Liveness::Unavailable { peer: None, .. })
            {
                let socket = self
                    .placeholder_socket(host)
                    .map_err(|_| anyhow::anyhow!("{why} and its process is not known"))?;
                anyhow::ensure!(
                    socket == host.socket(),
                    "{why} and its process is not known"
                );
                check_by_tag.push((socket, Some(why)));
            }
        }

        // Check before fencing even the first stage. Held terminals
        // with a known process never use their socket for discovery, so
        // a refused directory cannot invalidate adoption (R-9K9QQ).
        let state = std::path::absolute(&self.state_dir)?;
        if !records.is_empty() || !check_by_tag.is_empty() {
            crate::hosts::existing_hosts_dir(&state)?;
        }
        if !agent_records.is_empty() || direct.is_some() {
            crate::hosts::existing_agents_dir(&state)?;
        }
        // Every record at once, within settling's own budget: each can
        // wait for its first stage and for a stray second stage.
        type Settling<'a> = Pin<Box<dyn Future<Output = anyhow::Result<RecordedHost>> + Send + 'a>>;
        let mut settlings: Vec<Settling<'_>> = records
            .iter()
            .map(|(path, record, socket)| {
                Box::pin(async move {
                    let wanted = RecordFor::Session(session_id);
                    if target.is_none() {
                        return self
                            .settle_recorded_host(wanted, path, record, socket)
                            .await;
                    }
                    // Replace may reclaim its own unavailable main terminal.
                    // Delete's session-wide tag check alone would also admit
                    // a different launch or a tab (R-RZ3CE).
                    let conflict = |why| replacement_conflict(Some(path), why);
                    let settled = self
                        .settle_unheld_terminal(
                            session_id,
                            record,
                            socket,
                            true,
                            conflict,
                            anyhow::Error::msg,
                        )
                        .await?;
                    if let AtRecordedSocket::Answered { info, .. } = &settled
                        && let Ok(tag) = HostTag::decode(&info.tag)
                        && (tag.session_id != session_id
                            || !matches!(tag.role, HostRole::Agent { generation, .. }
                            if Some(generation) == recorded_generation(path)))
                    {
                        return Err(conflict(Self::wrong_terminal_advice(
                            tag.session_id == session_id,
                        ))
                        .into());
                    }
                    classify(wanted, path, socket.clone(), settled).await
                }) as Settling<'_>
            })
            .collect();
        for (socket, lost) in &check_by_tag {
            settlings.push(Box::pin(async move {
                // A placeholder may be the only reference to this socket.
                let _scan = if target.is_some() {
                    let scan = self.host_scan.read().await;
                    if let Some(name) = socket.file_name() {
                        self.check_unheld_terminal(
                            &self.other_terminals(session_id).await,
                            session_id,
                            name,
                            true,
                            "try again.",
                        )
                        .await
                        .map_err(|why| replacement_conflict(None, why))?;
                    }
                    Some(scan)
                } else {
                    None
                };
                settle_by_tag(session_id, socket.clone(), *lost).await
            }));
        }
        // The runtime's socket is told apart by name (its path is spelled
        // from the absolute state directory, a record's may not be), and
        // every other runtime's is off limits (R-K6QFQ). The session map is
        // only read when there is an agent record to settle.
        let runtime_socket = direct.and_then(|direct| agent_host_name(direct.socket()));
        let adopted = direct.and_then(DirectAgentHandle::adopted_process);
        let held = if agent_records.is_empty() {
            std::collections::HashSet::new()
        } else {
            let mut held = self.held_agent_sockets().await;
            if let Some(runtime) = &runtime_socket {
                held.remove(runtime);
            }
            held
        };
        type AgentSettling<'a> =
            Pin<Box<dyn Future<Output = anyhow::Result<RecordedAgentHost>> + Send + 'a>>;
        let agent_settlings: Vec<AgentSettling<'_>> = agent_records
            .iter()
            .map(|(path, record)| {
                let held = &held;
                let runtime = runtime_socket.as_ref();
                Box::pin(async move {
                    self.settle_agent_record(session_id, path, record, runtime, adopted, held)
                        .await
                }) as AgentSettling<'_>
            })
            .collect();
        let (settled, agent_settled) = tokio::join!(
            join_until(settlings, deadline),
            join_until(agent_settlings, deadline)
        );
        // Both recorded and tag-only replies are here. Keep the main
        // answer before the first error or timeout in either set can
        // discard it. Leave the connections in place for teardown.
        if let Some(main) = placeholder {
            *observed = settled
                .iter()
                .flatten()
                .find_map(|answer| PlaceholderAgent::at(main, answer.as_ref().ok()?));
        }
        let mut agent_hosts = Vec::new();
        for ((path, _), settled) in agent_records.iter().zip(agent_settled) {
            match settled {
                Some(host) => {
                    let host = host?;
                    if let Some(target) = target
                        && matches!(host, RecordedAgentHost::Unreadable { .. })
                    {
                        target.check_unreadable(path, true)?;
                    }
                    agent_hosts.push(host);
                }
                None => {
                    warn!(record = %path.display(), "agent check timed out");
                    anyhow::bail!(
                        "the recorded agent process could not be checked within {budget:?}"
                    )
                }
            }
        }
        // A damaged record may have been the only one naming the active
        // direct runtime. Its own socket still identifies a host we must
        // check and end after the runtime closes (R-FYA95).
        if let Some(direct) = direct
            && !agent_hosts
                .iter()
                .any(|host| matches!(host, RecordedAgentHost::Held { .. }))
        {
            crate::hosts::check_agent_socket(direct.socket())?;
            agent_hosts.push(RecordedAgentHost::Held {
                socket: direct.socket().to_owned(),
                adopted,
            });
        }
        let mut settled = settled.into_iter();
        let mut hosts = Vec::new();
        for ((path, _, _), settled) in records.iter().zip(settled.by_ref()) {
            match settled {
                Some(host) => {
                    let host = host?;
                    if let Some(target) = target
                        && matches!(host, RecordedHost::Unreadable { .. })
                    {
                        target.check_unreadable(path, false)?;
                    }
                    hosts.push(host);
                }
                None => anyhow::bail!(
                    "the terminal host recorded in {} could not be settled within {budget:?}",
                    path.display()
                ),
            }
        }
        let mut unrecorded_main_running = false;
        for (socket, _) in &check_by_tag {
            match settled.next().flatten() {
                Some(host) => {
                    let host = host?;
                    if agent.is_some_and(|main| main.socket().file_name() == socket.file_name())
                        && let RecordedHost::Ours { tag, info, .. } = &host
                    {
                        unrecorded_main_running =
                            matches!(tag.role, HostRole::Agent { .. }) && info.child_exit.is_none();
                    }
                    hosts.push(host);
                }
                None => anyhow::bail!(
                    "this session's terminal host at {} could not be settled within {budget:?}",
                    socket.display()
                ),
            }
        }
        Ok(SessionHosts {
            unrecorded_main_running,
            damaged,
            session_id: session_id.to_owned(),
            hosts,
            agent_hosts,
            tabs,
            placeholder_tabs,
            budget,
        })
    }

    /// Settle one of session `session_id`'s direct-agent launch records
    /// (`record`, read from `path`) for Delete, before anything is torn
    /// down (module docs, "A directly integrated agent's agent hosts").
    ///
    /// Every record's socket directory is checked and its first stage
    /// fenced, the runtime's own included, so nothing can start a host
    /// there once Delete has looked (R-MARCS, R-9K9QQ). The record naming
    /// `runtime` (the socket the session's runtime drives) is
    /// [`RecordedAgentHost::Held`] without contact. Any other is looked up
    /// through the checked lookup a keyed retry uses
    /// ([`look_up_agent_record`]), refusing a socket another runtime in
    /// `held` drives, and its connection is kept when the host's tag names
    /// this session, of whatever launch generation: Delete ends every run
    /// of the session (R-QNMRT, R-BYFGV).
    ///
    /// A host that does not answer usefully but whose process is known is
    /// [`RecordedAgentHost::Unreadable`], for the guard to refuse or the
    /// teardown to signal (R-JTD92). `Err` is a refusal that touched
    /// nothing beyond the fence: the directory refused or unreadable, a
    /// first stage that could not be confirmed ended, a host that does not
    /// answer usefully whose process is not known, or one whose tag is
    /// another session's or cannot be read (R-EEMBV, R-NNGTQ).
    ///
    /// `adopted` is the process the runtime adopted for its host, carried
    /// into [`RecordedAgentHost::Held`].
    async fn settle_agent_record(
        &self,
        session_id: &str,
        path: &std::path::Path,
        record: &AgentLaunchRecord,
        runtime: Option<&HostName>,
        adopted: Option<HostProcess>,
        held: &std::collections::HashSet<HostName>,
    ) -> anyhow::Result<RecordedAgentHost> {
        if runtime == Some(&record.socket) {
            let socket =
                fence_agent_record_start(&self.state_dir, path, record, &self.seams.faults).await?;
            return Ok(RecordedAgentHost::Held { socket, adopted });
        }
        match look_up_agent_record(
            &self.state_dir,
            path,
            record,
            &self.seams.faults,
            held,
            true,
        )
        .await
        {
            AtAgentRecord::Gone { socket } => Ok(RecordedAgentHost::Gone { socket }),
            AtAgentRecord::Answered {
                socket,
                mut connection,
                info,
            } => match agent_host_tag_refusal(&info.tag, session_id) {
                None => {
                    let tag = info.tag;
                    // The connection started no stream and sent no input,
                    // so no record can come before a reply.
                    let (child, info) = pin_child(&mut *connection).await.map_err(|error| {
                        warn!(socket = %socket.display(), error = %agent_client_problem(&error), "agent host stopped answering");
                        anyhow::Error::msg(request_cause(&error))
                            .context("Farhelm couldn't tell whether the agent is still running")
                    })?;
                    let child = match child {
                        Child::Running(root) => Some(root),
                        Child::Reaped => None,
                        Child::Unpinned => {
                            warn!(socket = %socket.display(), pid = info.child_pid, "unreadable agent child");
                            anyhow::bail!(
                                "Farhelm could not check the agent (process {}) or confirm that \
                                 its process tree was cleaned up. Farhelm left the agent alone",
                                info.child_pid
                            )
                        }
                    };
                    Ok(RecordedAgentHost::Ours {
                        socket,
                        connection,
                        tag,
                        child,
                    })
                }
                Some(why) => {
                    warn!(record = %path.display(), socket = %socket.display(), %why, "agent tag refused");
                    Err(anyhow::anyhow!(
                        "Farhelm left that process alone because the recorded agent process {why}"
                    ))
                }
            },
            AtAgentRecord::NoAnswer {
                socket,
                peer: Some(peer),
                error,
            } => Ok(RecordedAgentHost::Unreadable {
                socket,
                peer,
                why: format!("{error:#}"),
            }),
            AtAgentRecord::NoAnswer {
                peer: None, error, ..
            }
            | AtAgentRecord::Unresolved(error) => Err(error.context(
                "a run of this session's agent could not be checked, so it may still be running",
            )),
        }
    }

    /// The socket a startup placeholder stands for, spelled the way a launch
    /// record's socket is ([`Supervisor::named_socket`]), so that the record
    /// naming it, if any, compares equal. An error when the placeholder's
    /// path does not end in a host socket name (a startup that could not
    /// tell which socket the row's host is at records the socket directory
    /// itself): then nothing says which host is the session's, and Delete
    /// refuses rather than guess. The unnamed placeholder for a damaged
    /// record is handled separately by [`unnamed_after_damage`].
    fn placeholder_socket(&self, placeholder: &HostTerminal) -> anyhow::Result<PathBuf> {
        let name = placeholder
            .socket()
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(HostName::parse)
            .with_context(|| {
                format!(
                    "this session's terminal host could not be identified at startup ({}), so \
                     which host to end is not known",
                    placeholder.socket().display()
                )
            })?;
        self.named_socket(&name)
    }

    /// The paths of `session_id`'s launch records, in the launch directory:
    /// every agent launch's (every generation's) and every host tab's
    /// (`launch::LaunchFileOf::Tab`, R-WBJ5C). Delete
    /// settles both kinds, and a restart that ended a host reads them all to
    /// remove the ones naming it. A caller acting on the agent's launches
    /// alone must skip the tab records, as a Restart's
    /// `settle_outstanding_launches` does: a tab record names a tab host,
    /// whose shell is not the agent's.
    pub(crate) async fn launch_records_of(&self, session_id: &str) -> anyhow::Result<Vec<PathBuf>> {
        Ok(self.launch_files_of(session_id).await?.records)
    }

    /// Never allocate from a partial listing. A restored row can predate
    /// any of these artifacts, including ones whose hosts have since gone.
    pub(super) async fn launch_files_of(&self, session_id: &str) -> anyhow::Result<LaunchFiles> {
        let launch_dir = self.state_dir.join("launch");
        let mut entries = match tokio::fs::read_dir(&launch_dir).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(LaunchFiles::default());
            }
            Err(error) => {
                return Err(anyhow::Error::new(error).context(format!(
                    "listing {} for launch records",
                    launch_dir.display()
                )));
            }
        };
        let mut files = LaunchFiles::default();
        while let Some(entry) = entries
            .next_entry()
            .await
            .with_context(|| format!("listing {} for launch records", launch_dir.display()))?
        {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Some((id, owner)) = crate::launch::parse_launch_file_name(&name) else {
                continue;
            };
            if id != session_id {
                continue;
            }
            if let crate::launch::LaunchFileOf::Launch(generation) = owner {
                files.highest = files.highest.max(Some(generation));
                files.has_profile_record |= crate::launch::is_profile_record_name(&name);
            }
            if name.ends_with(".host") {
                files.records.push(entry.path());
            }
        }
        files.records.sort();
        Ok(files)
    }

    /// Settle a terminal host for Delete or a tab close. The caller
    /// must have checked the directory and ruled out a socket held by a
    /// runtime before even fencing the first stage (R-9K9QQ, R-K6QFQ).
    pub(super) async fn settle_recorded_host(
        &self,
        wanted: RecordFor<'_>,
        path: &std::path::Path,
        record: &LaunchHostRecord,
        socket: &std::path::Path,
    ) -> anyhow::Result<RecordedHost> {
        let settled = self
            .settle_launch_record(record, socket)
            .await
            .map_err(|why| {
                anyhow::anyhow!(
                    "Farhelm couldn't confirm that the startup process {} recorded in {} has ended: {why}",
                    record.starter.pid,
                    path.display(),
                )
            })?;
        classify(wanted, path, socket.to_owned(), settled).await
    }
}

/// Reload leaves the hosts directory itself as the address when a
/// damaged agent launch has no readable socket name. A damaged tab (or
/// any damage beside a real socket name) never waives a host check.
fn unnamed_after_damage(host: &HostTerminal, damaged: &[PathBuf]) -> bool {
    matches!(
        host.liveness(),
        Liveness::Unavailable {
            reason: crate::hosts::Unavailability::Unidentified(_),
            ..
        }
    ) && host
        .socket()
        .file_name()
        .is_some_and(|name| name == crate::hosts::HOSTS_DIR_NAME)
        && damaged.iter().any(|path| {
            matches!(
                path.file_name()
                    .and_then(|name| name.to_str())
                    .and_then(crate::launch::parse_launch_file_name),
                Some((_, crate::launch::LaunchFileOf::Launch(_)))
            )
        })
}

/// Close needs to distinguish a foreign terminal from an unreadable
/// record without copying the socket path into the tab strip. Delete
/// keeps the path in its diagnostic.
#[derive(Debug, thiserror::Error)]
#[error("the saved record points to {}, which now belongs to another terminal", .0.display())]
pub(super) struct OtherTerminal(PathBuf);

/// A readable tag must match the operation even if the launch record
/// would have let it end an unreadable host by its verified process.
async fn classify(
    wanted: RecordFor<'_>,
    path: &std::path::Path,
    socket: PathBuf,
    settled: AtRecordedSocket,
) -> anyhow::Result<RecordedHost> {
    use crate::hosts::Unavailability;

    // Keep the fresh diagnosis through both ways verification can fail.
    // A tab may have been merely busy when we last tried to adopt it.
    let unreadable = async |socket: PathBuf,
                            peer: Option<HostProcess>,
                            why: String,
                            cause: Option<Unavailability>| {
        let refusal = |error: anyhow::Error| match &cause {
            Some(reason)
                if matches!(wanted, RecordFor::Tab(..)) && reason.is_from_newer_version() =>
            {
                error.context(reason.clone())
            }
            _ => error,
        };
        match peer {
            Some(peer) => {
                // Only a tab record can authorize ending an unreadable host
                // under the tab warning (R-JTD92). A readable tag below speaks
                // for itself, including when the record names a foreign host.
                let tab_id = match wanted {
                    RecordFor::Tab(_, id) => Some(id.to_owned()),
                    RecordFor::Session(_) => match path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .and_then(crate::launch::parse_launch_file_name)
                    {
                        Some((_, crate::launch::LaunchFileOf::Tab(id))) => Some(id.to_owned()),
                        Some((_, crate::launch::LaunchFileOf::Launch(_))) | None => None,
                    },
                };
                // A socket lookup can find a candidate by basename alone. Reject
                // a mismatch before sealing or sweeping. The signal checks again,
                // including when this peer went away.
                if tab_id.is_some() {
                    crate::hosts::process::verify_off_worker(&peer, &socket)
                        .await
                        .map_err(|e| refusal(e.into()))?;
                }
                Ok(RecordedHost::Unreadable {
                    socket,
                    peer,
                    problem: cause.as_ref().map(Unavailability::tab_problem),
                    why,
                    tab_id,
                })
            }
            None => Err(refusal(anyhow::anyhow!(
                "the terminal at {} cannot be read ({why}) and its process is not known, \
             so Farhelm can't tell whether it ended",
                socket.display()
            ))),
        }
    };
    match settled {
        AtRecordedSocket::Gone => Ok(RecordedHost::Gone { socket }),
        AtRecordedSocket::Answered { connection, info } => match HostTag::decode(&info.tag) {
            Ok(tag) if wanted.accepts(&tag) => Ok(RecordedHost::Ours {
                socket,
                connection,
                tag,
                info,
            }),
            Ok(_) => Err(OtherTerminal(socket).into()),
            Err(unreadable_tag) => {
                let peer = connection.peer();
                unreadable(
                    socket,
                    peer,
                    unreadable_tag.to_string(),
                    Some(Unavailability::UnreadableTag(unreadable_tag)),
                )
                .await
            }
        },
        AtRecordedSocket::NoAnswer(error) => {
            let why = error.to_string();
            let (peer, cause) = match error {
                ConnectError::Unavailable { reason, peer } => {
                    (peer, Some(Unavailability::Connect(reason)))
                }
                ConnectError::Busy { peer } => (peer, None),
                ConnectError::Gone(_) => (None, None),
            };
            unreadable(socket, peer, why, cause).await
        }
        AtRecordedSocket::NoInfo { error, peer } => {
            unreadable(socket, peer, error.to_string(), None).await
        }
    }
}

/// With no record to authorize a signal, keep a checked connection
/// or refuse (R-DMQQK, R-1THJK). `lost` names a formerly held terminal
/// whose process was never pinned. Only an unrecorded startup placeholder
/// can be settled by the socket alone being gone.
async fn settle_by_tag(
    session_id: &str,
    socket: PathBuf,
    lost: Option<&str>,
) -> anyhow::Result<RecordedHost> {
    let unproven = |socket: &std::path::Path, why: String| {
        let cause = lost.unwrap_or("this session's terminal host has no launch record");
        anyhow::anyhow!(
            "{cause}, and {why} at {}, so nothing shows it is this session's; nothing was signalled",
            socket.display()
        )
    };
    let mut connection = match HostConnection::connect_with(&socket, StopLimits::default().client)
        .await
    {
        Ok(connection) => connection,
        Err(ConnectError::Gone(_)) if lost.is_none() => return Ok(RecordedHost::Gone { socket }),
        Err(error) => return Err(unproven(&socket, format!("it does not answer ({error})"))),
    };
    let info = match connection.info().await {
        Ok(info) => info,
        Err(error) => {
            return Err(unproven(
                &socket,
                format!("it did not report itself ({error})"),
            ));
        }
    };
    match HostTag::decode(&info.tag) {
        Ok(tag) if tag.session_id == session_id => Ok(RecordedHost::Ours {
            socket,
            connection: Box::new(connection),
            tag,
            info,
        }),
        Ok(tag) => Err(anyhow::anyhow!(
            "this session's terminal host socket {} now serves a host for another terminal \
             ({tag:?}); nothing was touched",
            socket.display()
        )),
        Err(unreadable) => Err(unproven(
            &socket,
            format!("its tag cannot be read ({unreadable})"),
        )),
    }
}

/// Evidence from the checked connection to the main startup placeholder.
/// Keep the answer even on refusal. On success the connection itself
/// stays in SessionHosts through teardown.
pub(super) struct PlaceholderAgent {
    pub(super) role: HostRole,
    pub(super) running: bool,
    pub(super) peer: Option<HostProcess>,
}

impl PlaceholderAgent {
    /// The agent and whether its child still runs at the main startup
    /// placeholder's socket. Settlement can be the first time that host
    /// answers. Even an exited child can disprove the restored row's
    /// identity. A live host elsewhere is still a leftover run (R-QNMRT).
    fn at(main: &HostTerminal, host: &RecordedHost) -> Option<Self> {
        match host {
            RecordedHost::Ours {
                socket,
                tag,
                info,
                connection,
            } if socket.file_name() == main.socket().file_name()
                && matches!(tag.role, HostRole::Agent { .. }) =>
            {
                Some(Self {
                    role: tag.role.clone(),
                    running: info.child_exit.is_none(),
                    peer: connection.peer(),
                })
            }
            _ => None,
        }
    }
}

/// Name a visible tab as the strip does (R-PEVNX). Delete passes two
/// lists, so restore creation order before assigning duplicate numbers.
/// A positional label alone can change as soon as a sibling closes.
pub(super) fn refusal_tab_name<'a>(
    tabs: impl IntoIterator<Item = &'a HostTab>,
    id: &str,
) -> String {
    let mut listed: Vec<_> = tabs.into_iter().filter(|tab| !tab.finished()).collect();
    listed.sort_unstable_by_key(|tab| (tab.created_ns, tab.tab_id.as_str()));
    let Some(index) = listed
        .iter()
        .position(|tab| tab.tab_id == id && tab.number.is_some())
    else {
        return "a terminal tab".into();
    };
    let tabs: Vec<_> = listed.into_iter().map(HostTab::tab_info).collect();
    format!("Terminal {}", farhelm_proto::tab_numbers(&tabs)[index])
}

impl SessionHosts {
    /// A main terminal settled by tag alone can reveal an agent the
    /// warning didn't cover. A record normally makes this a leftover
    /// run (R-QNMRT), except for an unconfirmed launch (R-9BG71).
    pub(crate) fn unrecorded_main_running(&self) -> bool {
        self.unrecorded_main_running
    }

    /// An unavailable runtime with no process identity may have lost
    /// the host since preflight. Only a retained answer can stand in
    /// for the runtime's missing identity (R-1THJK).
    pub(super) fn checked_by_tag(&self, host: &HostTerminal) -> bool {
        host.adopted_process().is_none()
            && self.hosts.iter().any(|recorded| {
                matches!(recorded,
            RecordedHost::Ours { socket, .. } if socket == host.socket())
            })
    }

    /// Include placeholders since they occupy places on the same strip.
    fn refusal_tab_name(&self, id: &str) -> String {
        refusal_tab_name(self.tabs.iter().chain(&self.placeholder_tabs), id)
    }

    /// Describe the shell independently of whether Delete can finish
    /// cleanup. A fresh reply takes precedence over the old handle, but
    /// a session tag alone doesn't tell us which tab answered.
    fn held_shell_exited(&self, tab: &HostTab, status: &crate::hosts::HostStatus) -> bool {
        if let Some(RecordedHost::Ours { tag, info, .. }) = self
            .hosts
            .iter()
            .find(|host| host.socket() == tab.host.socket())
        {
            return matches!(&tag.role, HostRole::Tab { tab_id, .. } if *tab_id == tab.tab_id)
                && info.child_exit.is_some();
        }
        tab.shell_reaped || status.reaped_at_adoption()
    }

    /// The caller adds the consequence and the recovery advice for
    /// this kind of Delete. A known exit changes neither.
    fn unconfirmed_cleanup(&self, tab: &HostTab) -> String {
        format!(
            "the shell in {} exited, but Farhelm couldn't confirm that cleanup finished",
            self.refusal_tab_name(&tab.tab_id)
        )
    }

    /// Keep the connection problem unless Delete has since reached
    /// the terminal itself. In that case the old diagnosis (e.g. that
    /// the terminal couldn't be identified) can be misleading.
    fn held_cleanup_problem(&self, tab: &HostTab, reason: &crate::hosts::Unavailability) -> String {
        let mut why = self.unconfirmed_cleanup(tab);
        if !self.checked_by_tag(&tab.host) {
            why.push_str(&format!(" ({})", reason.tab_problem()));
        }
        why
    }

    /// The sweep's roots: the program of every answering host of the
    /// session that still runs it, pinned to its start identity over the
    /// connection (two `Info`s around reading the process,
    /// `hosts::terminal::pin_child`), so the sweep reaches the program's
    /// whole tree even where no process in it carries a marker. The
    /// verified agent hosts of a direct agent's earlier runs give the child
    /// the preflight pinned over the same kind of connection, rechecked
    /// against the process table here; the agent host the session's runtime
    /// holds is rooted by the caller from the runtime's own pin. A host
    /// whose child has been reaped gives no root, never its old pid; an
    /// unreadable host gives none without a previously pinned root (module docs).
    ///
    /// `unread` says whether a held tab whose host became unreadable before
    /// we took its root refuses, as it did for [`Self::untold`], and as
    /// there a tab whose close confirmed its host ended
    /// ([`HostTab::host_ended`]) never does (R-FECXS). When it does not
    /// refuse, its pinned child is still its root. The check runs again
    /// here, under a warning that covered the tab too, because a tab that
    /// answered a moment ago may have no adopted process: a platform can
    /// refuse to name the peer. Ending such a tab would mean trusting
    /// whatever serves its socket now, and here is the last point where a
    /// refusal still leaves the session whole.
    ///
    /// A child can outlive a host known to be gone, so
    /// both kinds of Delete still check the pinned child in that case.
    /// Preserve the tab role even when the process table hides its marker.
    ///
    /// An error when a host stops answering, or says its child runs while
    /// the child cannot be read: a child that may still run without a root
    /// is unexamined, and the caller refuses rather than sweep without it.
    pub(super) async fn sweep_roots(
        &mut self,
        unread: UnreadTabs,
    ) -> anyhow::Result<HostSweepRoots> {
        self.checked_roots(unread, "deleting").await
    }

    /// Pin the same children for both operations. Which records took
    /// part in preflight determines which agents and tabs they can reach.
    async fn checked_roots(
        &mut self,
        unread: UnreadTabs,
        action: &str,
    ) -> anyhow::Result<HostSweepRoots> {
        let mut roots = HostSweepRoots::default();
        let mut unverified = None;
        for tab in self.tabs.iter().chain(&self.placeholder_tabs) {
            let status = tab.host.status();
            // A startup placeholder can never answer, so the guard settled
            // its host from the launch record instead and counted what it
            // found. A runtime without a pinned process can also have
            // a fresh checked connection. If we have neither, even
            // unconditional permission cannot establish ownership.
            // A tab whose close saw its host end is not unreadable in that
            // sense: its runtime was aborted before it could read the host
            // dead, and the tab strip already hides it.
            if !tab.host_ended
                && !tab.host.is_startup_placeholder()
                && let Liveness::Unavailable { reason, peer } = &status.liveness
            {
                let unknown = peer.is_none()
                    && tab.host.adopted_process().is_none()
                    && !self.checked_by_tag(&tab.host);
                if unknown || unread.refuse(tab) {
                    debug!(tab = %tab.tab_id, %reason, "tab unreadable before Delete's sweep");
                    let why = format!(
                        "{} cannot be read ({})",
                        self.refusal_tab_name(&tab.tab_id),
                        reason.tab_problem()
                    );
                    if unknown {
                        anyhow::bail!("{why} and its process is not known");
                    }
                    // Another root that cannot be pinned would refuse even
                    // with consent. Keep checking before offering a warning.
                    unverified = Some(if self.held_shell_exited(tab, &status) {
                        self.held_cleanup_problem(tab, reason)
                    } else {
                        why
                    });
                }
            }
            match status.pinned_child_root() {
                Ok(Some(root)) => roots.tabs.push(root),
                Ok(None) => {}
                Err(why) => {
                    debug!(tab = %tab.tab_id, %why, "could not identify shell before Delete's sweep");
                    anyhow::bail!(
                        "Farhelm couldn't identify the shell in {} before deleting ({why})",
                        self.refusal_tab_name(&tab.tab_id)
                    );
                }
            }
        }
        for host in &mut self.hosts {
            let RecordedHost::Ours {
                socket,
                connection,
                tag,
                ..
            } = host
            else {
                continue;
            };
            let (child, info) = pin_child(&mut **connection).await.with_context(|| {
                format!(
                    "reading the terminal host at {} before {action}",
                    socket.display()
                )
            })?;
            match child {
                Child::Running(root) => match &tag.role {
                    HostRole::Agent { .. } => roots.agents.push(root),
                    HostRole::Tab { .. } => roots.tabs.push(root),
                },
                Child::Reaped => {}
                Child::Unpinned => anyhow::bail!(
                    "the terminal host at {} says its child {} runs, but the child could not \
                     be read; refusing to sweep without it",
                    socket.display(),
                    info.child_pid
                ),
            }
        }
        // Each verified agent host no runtime holds (an earlier run of the
        // session's direct agent) roots the sweep at its child as the
        // preflight pinned it over the connection it checked the tag on
        // ([`RecordedAgentHost::Ours`], R-QNMRT), rechecked against the
        // process table now: ending the host after the sweep only hangs up
        // its child's process group, so its unmarked tree, or a child that
        // ignored the hangup, is reached only from this root. The host the
        // session's runtime holds is not here: its root is the one the
        // runtime pinned (the caller's), and connecting to it would take it
        // over (R-K6QFQ).
        for host in &self.agent_hosts {
            let RecordedAgentHost::Ours {
                socket,
                child: Some(child),
                ..
            } = host
            else {
                continue;
            };
            match child.recheck() {
                Ok(Some(root)) => roots.agents.push(root),
                Ok(None) => {}
                Err(why) => {
                    warn!(socket = %socket.display(), %why, "agent recheck failed");
                    anyhow::bail!(
                        "could not check the agent (process {}) before {action} ({why}). \
                         Farhelm cannot confirm that its process tree was cleaned up",
                        child.pid
                    )
                }
            }
        }
        if let Some(why) = unverified {
            return Err(super::core::RequestError::new(
                farhelm_proto::ErrorKind::DeleteNeedsUnconditional,
                format!("{why}, so nothing was deleted"),
            )
            .into());
        }
        Ok(roots)
    }

    /// Carry every host tab's containment selection into Delete, including
    /// placeholders whose tag could not be read. Only adding true tags
    /// would let the agent's scope hide unscoped tabs from the fallback.
    /// A tag recording a scope also gives Delete durable evidence to confirm that scope.
    pub(crate) fn add_tab_scopes(&self, session_id: &str, units: &mut super::sweep::ScopeUnits) {
        for tab in self.tabs.iter().chain(&self.placeholder_tabs) {
            units.extend_tab(
                crate::scope::tab_unit_name(session_id, &tab.tab_id),
                tab.scoped,
            );
        }
        for host in &self.hosts {
            match host {
                RecordedHost::Ours {
                    tag:
                        HostTag {
                            role: HostRole::Tab { tab_id, scoped, .. },
                            ..
                        },
                    ..
                } => {
                    units.extend_tab(crate::scope::tab_unit_name(session_id, tab_id), *scoped);
                }
                // A tab record can tell us which tab to end (R-JTD92),
                // but only its tag says whether the tab had a scope.
                // Keep the sweep for detached marked jobs.
                RecordedHost::Gone { .. } | RecordedHost::Unreadable { .. } => {
                    units.require_sweep()
                }
                RecordedHost::Ours { .. } => {}
            }
        }
    }

    /// Why a guarded Delete must refuse before teardown. Permission to
    /// close all tabs covers an unreadable tab when its handle kept the
    /// process it adopted or its launch record identified the socket and
    /// we know the process there. Neither permits ending an unreadable
    /// recorded agent host (R-9BG71, R-JTD92).
    ///
    /// A tab whose close confirmed its host ended ([`HostTab::host_ended`])
    /// is not asked about: its runtime was aborted before it read the host
    /// dead, so it may read "unavailable" while the host is known gone, and
    /// the tab strip already hides it. Refusing over it would block Delete on
    /// a tab the user cannot see until the reap's retry succeeds, as
    /// [`Self::live_tabs`] avoids for the open count (R-FECXS).
    ///
    /// A tab that reads gone is asked about while the host process its
    /// runtime adopted still runs. A re-adoption calls a tab gone when its
    /// socket file is missing, without looking for a process, and Delete
    /// does not settle such a tab's record (it would have found the process).
    /// So its shell may still run, unseen by the user (R-FECXS). The refusal
    /// lasts until the reap's close of the tab has ended the host. A
    /// warning that covered the tabs does not cover this one, since the
    /// user was not shown it. Even where Close saw the shell exit,
    /// Delete still has to account for the helper and cleanup. Use
    /// that exit only to explain what's left to check.
    pub(crate) fn untold(&self, unread: UnreadTabs) -> Option<Untold> {
        // A verified live shell outside the warning always needs a fresh
        // question. It outranks every host whose state is uncertain.
        let mut retryable = None;
        let hidden_placeholder = |id: &str| {
            self.placeholder_tabs
                .iter()
                .find(|tab| tab.tab_id == id && !tab.host_ended && tab.finished())
        };
        let hidden = |tab: &HostTab, exited: bool, problem: Option<&str>| {
            let mut why = if exited {
                self.unconfirmed_cleanup(tab)
            } else {
                "Farhelm lost its connection to a terminal tab and cannot tell \
                 whether its shell is still running"
                    .to_owned()
            };
            if let Some(problem) = problem {
                why.push_str(&format!(" ({problem})"));
            }
            Untold::Retryable(why)
        };
        for host in &self.hosts {
            // A socket can answer again before the reap restores the
            // tab to the strip. Seeing the shell ourselves doesn't mean
            // the user saw it when confirming Delete (R-9BG71).
            if let RecordedHost::Ours {
                tag:
                    HostTag {
                        role: HostRole::Tab { tab_id, .. },
                        ..
                    },
                info,
                ..
            } = host
                && info.child_exit.is_none()
                && hidden_placeholder(tab_id).is_some()
            {
                return Some(Untold::Live(
                    "a terminal tab that disappeared from the session still has a running shell"
                        .into(),
                ));
            }
        }
        if let Some(why) = self.unreadable_agent_host() {
            return Some(Untold::Standing(why));
        }
        for host in &self.hosts {
            let RecordedHost::Unreadable {
                socket,
                why,
                tab_id,
                problem,
                ..
            } = host
            else {
                continue;
            };
            let reason = |what: &str| {
                format!(
                    "the terminal at {} cannot be read ({why}) and Farhelm can't tell whether {what}",
                    socket.display()
                )
            };
            match (tab_id, unread) {
                (None, UnreadTabs::Refuse) => {
                    return Some(Untold::Standing(reason(
                        "the session's main program or a terminal tab is still running there",
                    )));
                }
                (None, _) => {
                    return Some(Untold::Standing(reason(
                        "the session's main program is still running there",
                    )));
                }
                // A missing socket can hide a placeholder before the
                // process search finds its host still running. The user
                // never saw that tab in the warning (R-9BG71).
                (Some(id), _) if let Some(tab) = hidden_placeholder(id) => {
                    // A repaired record can be the first source of a
                    // socket. Otherwise don't carry an exit across a
                    // record that now points somewhere else.
                    let same = tab.host.socket() == socket
                        || matches!(
                            tab.host.liveness(),
                            Liveness::Unavailable {
                                reason: crate::hosts::Unavailability::UnreadableTabRecord(_),
                                ..
                            }
                        );
                    retryable = Some(hidden(
                        tab,
                        same && (tab.shell_reaped || tab.host.status().reaped_at_adoption()),
                        *problem,
                    ));
                }
                (Some(_), UnreadTabs::EndKnown | UnreadTabs::End) => {}
                (Some(id), UnreadTabs::Refuse) => {
                    // A failed open can leave only a record (R-QM9QE).
                    // Even then, any listed tab brings up the warning
                    // covering all tabs when the user asks again.
                    if !self
                        .tabs
                        .iter()
                        .chain(&self.placeholder_tabs)
                        .any(|tab| !tab.finished())
                    {
                        return Some(Untold::Standing(reason(
                            "a terminal tab that never finished opening still has a running shell",
                        )));
                    }
                    retryable = Some(Untold::Retryable(reason(&format!(
                        "{} still has a running shell",
                        self.refusal_tab_name(id)
                    ))));
                }
            }
        }
        for tab in self.tabs.iter().filter(|tab| !tab.host_ended) {
            let status = tab.host.status();
            match &status.liveness {
                Liveness::Unavailable { reason, .. } if unread.refuse(tab) => {
                    debug!(tab = %tab.tab_id, %reason, "tab unreadable at Delete's consent check");
                    let why = if self.held_shell_exited(tab, &status) {
                        self.held_cleanup_problem(tab, reason)
                    } else {
                        format!(
                            "Farhelm can't tell whether the shell is still running because {} cannot be read ({})",
                            self.refusal_tab_name(&tab.tab_id),
                            reason.tab_problem()
                        )
                    };
                    if unread == UnreadTabs::EndKnown {
                        return Some(Untold::Standing(why));
                    }
                    retryable = Some(Untold::Retryable(why));
                }
                // An unreadable process table cannot say it ended.
                Liveness::Gone
                    if tab
                        .host
                        .adopted_process()
                        .is_some_and(|host| host.is_running().unwrap_or(true)) =>
                {
                    retryable = Some(hidden(tab, self.held_shell_exited(tab, &status), None));
                }
                Liveness::Running { .. }
                | Liveness::Exited { .. }
                | Liveness::Unavailable { .. }
                | Liveness::Gone => {}
            }
        }
        retryable
    }

    /// An earlier direct-agent run may still be alive in an unreadable
    /// host. Even a matched failed-run Delete cannot signal it (R-9BG71,
    /// R-JTD92). A verified earlier run is different. Delete roots and
    /// ends it like a leftover background job (R-QNMRT).
    fn unreadable_agent_host(&self) -> Option<String> {
        self.agent_hosts.iter().find_map(|host| match host {
            RecordedAgentHost::Unreadable { socket, why, .. } => {
                warn!(socket = %socket.display(), %why, "unreadable recorded agent host");
                Some(format!(
                    "Farhelm cannot tell whether this session's agent is still running ({why})"
                ))
            }
            RecordedAgentHost::Ours { .. }
            | RecordedAgentHost::Held { .. }
            | RecordedAgentHost::Gone { .. } => None,
        })
    }

    /// Split off the agent hosts the session's direct-agent launch records
    /// name, for Delete to end once the session's runtime has closed
    /// ([`SessionAgentHosts::end`]), after [`Self::end`] has ended the
    /// terminal hosts within their own budget.
    pub(crate) fn take_agent_hosts(&mut self) -> SessionAgentHosts {
        SessionAgentHosts {
            session_id: self.session_id.clone(),
            hosts: std::mem::take(&mut self.agent_hosts),
        }
    }

    /// A launch with no confirmed terminal rules out settling hosts. The
    /// runtimes we already hold can still prove a tab outlived a restart,
    /// so count those the same way before and after settling (R-JTD92).
    pub(super) fn live_held_tabs(tabs: &[HostTab]) -> usize {
        tabs.iter()
            .filter(|tab| {
                !tab.host_ended
                    && matches!(
                        tab.host.evidence(),
                        crate::hosts::HostEvidence::Owned { dead: false, .. }
                    )
            })
            .count()
    }

    /// How many of the session's tab hosts still run their program, as
    /// their `Info` said, or as a tab runtime's processed exit record has
    /// not yet said otherwise: open tabs, for Delete's guard. A tab whose
    /// close confirmed its host ended ([`HostTab::host_ended`]) is not open
    /// even while its aborted runtime still reads the host running, as the
    /// tab strip and Stop's guard agree (R-FECXS).
    pub(crate) fn live_tabs(&self) -> usize {
        let held = Self::live_held_tabs(&self.tabs);
        held + self
            .hosts
            .iter()
            .filter(|host| {
                matches!(
                    host,
                    RecordedHost::Ours {
                        tag: HostTag {
                            role: HostRole::Tab { .. },
                            ..
                        },
                        info: Info {
                            child_exit: None,
                            ..
                        },
                        ..
                    }
                )
            })
            .count()
    }

    /// End every host here, the tab runtimes' included, and `agent` (the
    /// agent terminal's runtime, when the session has one), at once, and
    /// confirm each ended, all within the budget counted from this call
    /// (module docs, "Ending them"). A tab runtime is ended the way the
    /// agent's is.
    ///
    /// `Err` lists every host that could not be confirmed ended, or was not
    /// within the budget, which may still run; the caller keeps the session
    /// for a retry. The agent's runtime may have been stopped by then
    /// (`HostTerminal::abort`, so that it does not take its host back
    /// mid-end), in which case the kept session's agent reads as
    /// unreachable until the retry, which ends the process the runtime
    /// adopted (`HostTerminal::adopted_process`, which an abort does not
    /// change) with the verified signal.
    pub(crate) async fn end(
        self,
        sup: &Supervisor,
        agent: Option<HostTerminal>,
    ) -> Result<(), String> {
        self.end_checked(sup, agent, None).await
    }

    /// A held terminal may lose its connection after preflight. Keep the
    /// caller's authority over the fallback connection as narrow as it was
    /// over the checked hosts.
    async fn end_checked(
        self,
        sup: &Supervisor,
        agent: Option<HostTerminal>,
        replacement: Option<ReplacementTarget<'_>>,
    ) -> Result<(), String> {
        let action = if replacement.is_some() {
            "Replace"
        } else {
            "Delete"
        };
        let deadline = tokio::time::Instant::now() + self.budget;
        let session_id = self.session_id.as_str();
        // Held here by tests, standing in for an end that does not finish.
        let gate = || async move {
            if let Some(gate) = sup.seams.faults.delete_host_end_gate() {
                gate().await;
            }
        };
        type Ending<'a> = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;
        let mut sockets: Vec<PathBuf> = Vec::new();
        let mut endings: Vec<Ending<'_>> = Vec::new();
        // A startup placeholder holds no host: `Supervisor::session_hosts`
        // settled its socket into `self.hosts` (from the record naming it, or
        // by its host's tag when none does) or refused, and it is ended from
        // there below. One whose socket is not there was never settled, and
        // is never ended (or signalled) on the strength of the placeholder
        // alone: refuse instead. A handle left by a failed re-adoption goes
        // the runtime's way, which ends the process it adopted.
        let agent = match agent {
            Some(agent) if agent.is_startup_placeholder() => {
                let settled = self
                    .hosts
                    .iter()
                    .any(|host| host.socket().file_name() == agent.socket().file_name());
                if !settled && !unnamed_after_damage(&agent, &self.damaged) {
                    return Err(format!(
                        "the terminal host at {} was never settled for this {action}, so it may \
                         still run",
                        agent.socket().display()
                    ));
                }
                None
            }
            // These connections are already in self.hosts. Do not
            // connect again and displace the one whose tag we checked.
            Some(agent) if self.checked_by_tag(&agent) => None,
            agent => agent,
        };
        if let Some(agent) = agent {
            let socket = agent.socket().to_path_buf();
            sockets.push(socket.clone());
            endings.push(Box::pin(async move {
                gate().await;
                match replacement {
                    Some(target) => target
                        .end_terminal(sup, &agent)
                        .await
                        .map_err(|error| format!("{error:#}")),
                    None => sup.end_launch_host(Some(&agent), &socket, session_id).await,
                }
            }));
        }
        for tab in &self.tabs {
            if self.checked_by_tag(&tab.host) {
                continue;
            }
            let socket = tab.host.socket().to_path_buf();
            sockets.push(socket.clone());
            endings.push(Box::pin(async move {
                gate().await;
                sup.end_launch_host(Some(&tab.host), &socket, session_id)
                    .await
            }));
        }
        for host in self.hosts {
            sockets.push(host.socket().to_owned());
            endings.push(Box::pin(async move {
                if !matches!(host, RecordedHost::Gone { .. }) {
                    gate().await;
                }
                host.end(sup).await
            }));
        }
        let outcomes = join_until(endings, deadline).await;
        let unconfirmed: Vec<String> = sockets
            .iter()
            .zip(outcomes)
            .filter_map(|(socket, outcome)| match outcome {
                Some(Ok(())) => None,
                Some(Err(why)) => Some(format!(
                    "the terminal host at {} may still run: {why}",
                    socket.display()
                )),
                None => Some(format!(
                    "the terminal host at {} was not confirmed ended within {action}'s budget for \
                     its terminal hosts",
                    socket.display()
                )),
            })
            .collect();
        if unconfirmed.is_empty() {
            Ok(())
        } else {
            Err(unconfirmed.join("; "))
        }
    }
}

impl SessionAgentHosts {
    /// End every agent host here at once, within `budget` counted from this
    /// call (R-GPRZM), once the caller has closed the session's runtime:
    /// the runtime's own host over a new connection
    /// ([`Supervisor::end_agent_host_adopted`], which checks the tag again
    /// and signals the adopted process if the host no longer answers), every
    /// other verified host over the connection the preflight checked it on
    /// ([`Supervisor::shut_down_agent_host`]), a host that did not answer
    /// with the verified signal to its known process
    /// ([`Supervisor::signal_agent_host`], R-JTD92), and a gone host's
    /// leftover socket file removed once judged gone again. A verified host
    /// whose shutdown is not confirmed still counts as ended when a fresh
    /// look then finds it gone ([`Supervisor::agent_host_confirmed_gone`]);
    /// one that answers that look is never shut down over it.
    ///
    /// Every signal goes to a process identified before teardown and
    /// rechecked against its start identity and `--socket` command line,
    /// never to whatever serves the socket now (R-FYA95). `Err` lists every
    /// host not confirmed ended, by then or at all; the caller keeps the
    /// session and its launch records for a retry.
    ///
    /// `unguarded` is whether the Delete is unconditional. Only then is the
    /// runtime's own host, when the runtime knows no adopted process for it
    /// and it no longer answers, ended with the verified signal to the
    /// process found serving its socket
    /// ([`Supervisor::end_agent_host_adopted`]).
    pub(crate) async fn end(
        self,
        sup: &Supervisor,
        budget: Duration,
        unguarded: bool,
    ) -> Result<(), String> {
        self.end_checked(sup, budget, unguarded, None).await
    }

    /// Only the runtime's own connection needs another ownership check.
    /// All other answering hosts stay on their preflight connections.
    async fn end_checked(
        self,
        sup: &Supervisor,
        budget: Duration,
        unguarded: bool,
        replacement: Option<ReplacementTarget<'_>>,
    ) -> Result<(), String> {
        let deadline = tokio::time::Instant::now() + budget;
        let session_id = self.session_id.as_str();
        type Ending<'a> = Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;
        let mut sockets: Vec<PathBuf> = Vec::new();
        let mut endings: Vec<Ending<'_>> = Vec::new();
        for host in self.hosts {
            match host {
                RecordedAgentHost::Held { socket, adopted } => {
                    sockets.push(socket.clone());
                    endings.push(Box::pin(async move {
                        match replacement {
                            Some(ReplacementTarget {
                                entry,
                                allow_other_agent,
                            }) => {
                                sup.end_agent_host_adopted_for_replace(
                                    &socket,
                                    entry,
                                    adopted,
                                    allow_other_agent,
                                )
                                .await
                            }
                            None => {
                                sup.end_agent_host_adopted(&socket, session_id, adopted, unguarded)
                                    .await
                            }
                        }
                    }));
                }
                RecordedAgentHost::Unreadable { socket, peer, why } => {
                    sockets.push(socket.clone());
                    endings.push(Box::pin(async move {
                        sup.signal_agent_host(&socket, &peer, &why).await
                    }));
                }
                RecordedAgentHost::Gone { socket } => {
                    sockets.push(socket.clone());
                    endings.push(Box::pin(async move {
                        sup.agent_host_found_gone(&socket).await;
                        Ok(())
                    }));
                }
                RecordedAgentHost::Ours {
                    socket, connection, ..
                } => {
                    sockets.push(socket.clone());
                    endings.push(Box::pin(async move {
                        // A kept connection that breaks (the host died after
                        // the preflight, say) is not an unended host: a fresh
                        // look that finds it gone counts as its end, rather
                        // than failing a Delete whose teardown is done.
                        match sup.shut_down_agent_host(&socket, *connection).await {
                            Ok(()) => Ok(()),
                            Err(_) if sup.agent_host_confirmed_gone(&socket).await => Ok(()),
                            Err(why) => Err(why),
                        }
                    }));
                }
            }
        }
        let outcomes = join_until(endings, deadline).await;
        let unconfirmed: Vec<String> = sockets
            .iter()
            .zip(outcomes)
            .filter_map(|(socket, outcome)| match outcome {
                Some(Ok(())) => None,
                Some(Err(why)) => Some(why),
                None => {
                    warn!(socket = %socket.display(), "agent shutdown timed out");
                    Some(format!(
                        "the agent process was not confirmed ended within {budget:?}"
                    ))
                }
            })
            .collect();
        if unconfirmed.is_empty() {
            Ok(())
        } else {
            Err(unconfirmed.join("; "))
        }
    }
}

/// The agent host name a socket path ends in. A runtime's socket is spelled
/// from the absolute state directory and a record's path may not be, so
/// hosts are compared by name, never by path.
fn agent_host_name(socket: &std::path::Path) -> Option<HostName> {
    HostName::parse(socket.file_name()?.to_str()?)
}

/// A host's end as confirmed or not, removing the socket file a confirmed
/// end by signal leaves.
async fn confirmed(
    sup: &Supervisor,
    socket: &std::path::Path,
    outcome: HostOutcome,
) -> Result<(), String> {
    match outcome {
        HostOutcome::Stopped(how) => {
            debug!(socket = %socket.display(), how = %how, "ended a recorded terminal host");
            sup.remove_ended_socket(socket).await;
            Ok(())
        }
        HostOutcome::Unconfirmed(why) => Err(why),
    }
}

/// Drive every future in `futures` at once, on the caller's task, until all
/// are done or `deadline` passes, and return each one's output in order:
/// `None` for one still running at the deadline, which is dropped there.
/// On the caller's task rather than spawned, so the futures may borrow (the
/// supervisor, here), which a spawned task cannot.
async fn join_until<'a, T>(
    futures: Vec<Pin<Box<dyn Future<Output = T> + Send + 'a>>>,
    deadline: tokio::time::Instant,
) -> Vec<Option<T>> {
    let mut pending: Vec<Option<_>> = futures.into_iter().map(Some).collect();
    let mut outputs: Vec<Option<T>> = pending.iter().map(|_| None).collect();
    let all = std::future::poll_fn(|cx| {
        let mut done = true;
        for (slot, output) in pending.iter_mut().zip(outputs.iter_mut()) {
            if let Some(future) = slot {
                match future.as_mut().poll(cx) {
                    Poll::Ready(value) => {
                        *output = Some(value);
                        *slot = None;
                    }
                    Poll::Pending => done = false,
                }
            }
        }
        if done { Poll::Ready(()) } else { Poll::Pending }
    });
    let _ = tokio::time::timeout_at(deadline, all).await;
    drop(pending);
    outputs
}

#[cfg(test)]
mod tests {
    //! Metadata retained for cleanup and the bounded join. Host execution is in
    //! `service::core::tests::host_terminals` (stand-in hosts) and
    //! `crates/farhelm/tests/e2e/host_terminals.rs` and `host_creates.rs`
    //! (real ones).

    use super::*;

    /// A scoped agent cannot cover a tab's unscoped or unavailable launch.
    /// Check both held and placeholder inputs: omitting placeholders used
    /// to drop exactly the evidence that prevents a false scope-only result.
    /// The ended handles below hold no socket or real host process.
    #[farhelm_testtrace::test]
    async fn delete_keeps_every_host_tabs_containment_selection() {
        let session = uuid::Uuid::new_v4().to_string();
        for placeholder in [false, true] {
            for scoped in [false, true] {
                let tab = HostTab {
                    number: None,
                    tab_id: uuid::Uuid::new_v4().to_string(),
                    created_ns: 0,
                    scoped,
                    host: HostTerminal::gone(std::path::Path::new("unused-host.sock"), None),
                    shell_reaped: false,
                    end_failed: false,
                    host_ended: false,
                    failed_ends: 0,
                    retry_at: None,
                };
                let mut hosts = SessionHosts {
                    unrecorded_main_running: false,
                    damaged: Vec::new(),
                    session_id: session.clone(),
                    hosts: Vec::new(),
                    agent_hosts: Vec::new(),
                    tabs: Vec::new(),
                    placeholder_tabs: Vec::new(),
                    budget: Duration::from_secs(1),
                };
                if placeholder {
                    hosts.placeholder_tabs.push(tab);
                } else {
                    hosts.tabs.push(tab);
                }
                let mut units =
                    super::super::sweep::ScopeUnits::recorded(crate::scope::unit_name(&session, 0));
                hosts.add_tab_scopes(&session, &mut units);
                units.normalize();
                assert_eq!(
                    units.needs_sweep(),
                    !scoped,
                    "placeholder={placeholder}, scoped={scoped}"
                );
            }
        }
        let hosts = SessionHosts {
            unrecorded_main_running: false,
            damaged: Vec::new(),
            session_id: session.clone(),
            hosts: vec![RecordedHost::Gone {
                socket: PathBuf::from("unread-tag.sock"),
            }],
            agent_hosts: Vec::new(),
            tabs: Vec::new(),
            placeholder_tabs: Vec::new(),
            budget: Duration::from_secs(1),
        };
        let mut units =
            super::super::sweep::ScopeUnits::recorded(crate::scope::unit_name(&session, 0));
        hosts.add_tab_scopes(&session, &mut units);
        assert!(
            units.needs_sweep(),
            "a missing tag cannot establish containment of old tab jobs"
        );
    }

    /// Delete's count of open tabs leaves out a tab whose close confirmed its
    /// host ended, even while the tab's runtime still reads the host running.
    ///
    /// Why: a close that ends a tab's host by the verified signal aborts the
    /// tab's runtime before it reads the host dead, and when the sweep after
    /// the end fails the tab stays held for the reap. Counted as open, it
    /// would make Delete ask about a tab the strip no longer shows
    /// (R-FECXS), unlike Stop's guard and the strip, which go by the same
    /// confirmation. Spec: with one tab on a running stand-in host, the count
    /// is 1 without `host_ended` and 0 with it.
    #[farhelm_testtrace::test]
    async fn a_tab_whose_close_confirmed_its_host_ended_is_not_open_for_delete() {
        let (running, _host) = crate::hosts::terminal::test_host::adopt_test_host(None).await;
        let hosts = |host_ended: bool| SessionHosts {
            unrecorded_main_running: false,
            damaged: Vec::new(),
            session_id: uuid::Uuid::new_v4().to_string(),
            hosts: Vec::new(),
            agent_hosts: Vec::new(),
            tabs: vec![HostTab {
                number: None,
                tab_id: uuid::Uuid::new_v4().to_string(),
                created_ns: 0,
                scoped: false,
                host: running.clone(),
                shell_reaped: false,
                end_failed: host_ended,
                host_ended,
                failed_ends: u32::from(host_ended),
                retry_at: None,
            }],
            placeholder_tabs: Vec::new(),
            budget: Duration::from_secs(1),
        };
        assert_eq!(
            hosts(false).live_tabs(),
            1,
            "premise: a tab on a running host is open"
        );
        assert_eq!(hosts(true).live_tabs(), 0);
    }

    /// Both of Delete's "cannot tell" checks, the guard's and the one just
    /// before the sweep, leave out a tab whose close confirmed its host
    /// ended, even while the tab's runtime reads the host unavailable.
    ///
    /// Why: the close aborts the tab's runtime before it reads the host
    /// dead, and that runtime then reads the host unattributed, which is
    /// unavailable. Asked about, the tab would make every guarded Delete
    /// refuse, naming a tab the strip no longer shows, until the reap's
    /// retry succeeded up to a minute later (R-FECXS). The check before the
    /// sweep once lacked the exemption, so a Delete the guard had let
    /// through still refused there. Both checks report an unnumbered tab
    /// until `host_ended`. Afterwards the guard allows Delete and the sweep
    /// still takes the shell as a root, since it may have ignored the hangup.
    #[farhelm_testtrace::test]
    async fn a_tab_whose_close_confirmed_its_host_ended_is_not_untold_for_delete() {
        // A tab that was adopted, so that it is no startup placeholder,
        // which the sweep never asks about, and has a pinned shell.
        let (adopted, _host) = crate::hosts::terminal::test_host::adopt_test_host(None).await;
        let shell = adopted.status().pinned_child_identity();
        assert!(shell.is_some(), "premise: the tab's shell is pinned");
        let hosts = |host_ended: bool| SessionHosts {
            unrecorded_main_running: false,
            damaged: Vec::new(),
            session_id: uuid::Uuid::new_v4().to_string(),
            hosts: Vec::new(),
            agent_hosts: Vec::new(),
            tabs: vec![HostTab {
                number: None,
                tab_id: "t1".to_owned(),
                created_ns: 0,
                scoped: false,
                host: adopted.unavailable_again(crate::hosts::terminal::Unavailability::Busy, None),
                shell_reaped: false,
                end_failed: host_ended,
                host_ended,
                failed_ends: u32::from(host_ended),
                retry_at: None,
            }],
            placeholder_tabs: Vec::new(),
            budget: Duration::from_secs(1),
        };
        let untold = hosts(false).untold(UnreadTabs::Refuse);
        assert!(
            matches!(&untold, Some(Untold::Retryable(why)) if why.contains("a terminal tab cannot be read")),
            "premise: an unreadable tab is untold: {untold:?}"
        );
        assert_eq!(hosts(true).untold(UnreadTabs::Refuse), None);

        let refused = hosts(false).sweep_roots(UnreadTabs::Refuse).await.map(drop);
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.to_string().contains("a terminal tab cannot be read")),
            "premise: an unreadable tab refuses a guarded sweep: {refused:?}"
        );
        let roots = hosts(true)
            .sweep_roots(UnreadTabs::Refuse)
            .await
            .expect("a tab whose host ended does not refuse the sweep");
        assert_eq!(roots.tabs, Vec::from_iter(shell));
    }

    /// A tab that reads gone holds a guarded Delete back only while the host
    /// process its runtime adopted still runs.
    ///
    /// Why: such a tab is hidden from the user, so a refusal that outlasted
    /// its host would block Delete on something nobody can see or fix. Spec:
    /// the same process and pid, as the running process and then under
    /// another start identity (which is how a reused pid looks), give a
    /// refusal and none, whether or not the warning covered the tabs: the
    /// user was not shown this one (R-9BG71).
    #[farhelm_testtrace::test]
    async fn a_gone_tab_is_untold_only_while_its_adopted_host_runs() {
        let running = crate::hosts::HostProcess::current(std::process::id())
            .expect("this process has an identity");
        let ended = crate::hosts::HostProcess {
            start: running.start.wrapping_add(1),
            ..running
        };
        let untold = |host, unread| {
            SessionHosts {
                unrecorded_main_running: false,
                damaged: Vec::new(),
                session_id: uuid::Uuid::new_v4().to_string(),
                hosts: Vec::new(),
                agent_hosts: Vec::new(),
                tabs: vec![HostTab {
                    number: None,
                    tab_id: "t1".to_owned(),
                    created_ns: 0,
                    scoped: false,
                    host,
                    shell_reaped: false,
                    end_failed: false,
                    host_ended: false,
                    failed_ends: 0,
                    retry_at: None,
                }],
                placeholder_tabs: Vec::new(),
                budget: Duration::from_secs(1),
            }
            .untold(unread)
        };
        for unread in [UnreadTabs::Refuse, UnreadTabs::EndKnown] {
            let refused = untold(HostTerminal::gone_for_test(running), unread);
            assert!(
                matches!(&refused, Some(Untold::Retryable(why)) if why.contains("lost its connection")),
                "{unread:?}: {refused:?}"
            );
            assert_eq!(
                untold(HostTerminal::gone_for_test(ended), unread),
                None,
                "{unread:?}"
            );
        }
        // A frozen or gone handle can still tell us what the host reported at
        // adoption. The exit explains the refusal without lifting it.
        #[cfg(target_os = "linux")]
        {
            use crate::hosts::terminal::test_host::{TestHostSpec, adopt_test_host_with};
            let (host, peer) = adopt_test_host_with(
                TestHostSpec {
                    exited: Some(0),
                    ..Default::default()
                },
                crate::hosts::Adoption::Recovered,
            )
            .await;
            peer.kill_child();
            let frozen = host.unavailable_again(
                crate::hosts::Unavailability::Connect(crate::hosts::Unavailable::NotAccepting),
                Some(running),
            );
            assert_eq!(frozen.adopted_process(), Some(running));
            let refused = untold(frozen, UnreadTabs::Refuse);
            assert!(
                matches!(&refused, Some(Untold::Retryable(why))
                if why.contains("shell in a terminal tab exited") && why.contains("cleanup")
                    && why.contains("helper process appeared to be running")),
                "{refused:?}"
            );
            let gone = HostTerminal::gone(host.socket(), Some(&host));
            assert_eq!(gone.adopted_process(), Some(running));
            for unread in [UnreadTabs::Refuse, UnreadTabs::EndKnown] {
                let refused = untold(gone.clone(), unread);
                assert!(
                    matches!(&refused, Some(Untold::Retryable(why))
                    if why.contains("shell in a terminal tab exited") && why.contains("cleanup")),
                    "{refused:?}"
                );
            }
            host.abort();
            peer.close().await;
        }
    }

    /// A tab that stopped answering stops holding a Delete back only when
    /// the warning covered the tabs and its handle still knows the process
    /// it adopted, at the guard's check and at the one before the sweep.
    ///
    /// Why: a user who agreed to close every tab was refused over the one
    /// that had hung, with no way to be rid of it. What must still refuse is
    /// a tab nobody was told about, and one whose process was never known,
    /// where ending "the tab" would mean trusting whatever serves its socket
    /// by now (R-9BG71, R-FECXS). Spec: one unavailable tab, whose handle
    /// holds this process or holds none. With tabs covered and a process
    /// held, neither check refuses; with none held, or with tabs not
    /// covered, both checks refuse without exposing an unnumbered tab's
    /// internal id. The handle with no process is a runtime's on a
    /// platform that names no peer. A startup placeholder is never among
    /// these tabs. Its record is settled instead.
    /// A fresh question can cover a tab omitted from the first one. It
    /// cannot help a handle that lacks the process it needs to end.
    #[farhelm_testtrace::test]
    async fn a_hung_tab_is_let_through_only_when_covered_and_its_process_is_known() {
        let running = crate::hosts::HostProcess::current(std::process::id())
            .expect("this process has an identity");
        let busy = || crate::hosts::terminal::Unavailability::Busy;
        let hosts = |held: bool| SessionHosts {
            unrecorded_main_running: false,
            damaged: Vec::new(),
            session_id: uuid::Uuid::new_v4().to_string(),
            hosts: Vec::new(),
            agent_hosts: Vec::new(),
            tabs: vec![HostTab {
                number: None,
                tab_id: "t1".to_owned(),
                created_ns: 0,
                scoped: false,
                host: if held {
                    HostTerminal::gone_for_test(running).unavailable_again(busy(), None)
                } else {
                    HostTerminal::unnamed_for_test(busy())
                },
                shell_reaped: false,
                end_failed: false,
                host_ended: false,
                failed_ends: 0,
                retry_at: None,
            }],
            placeholder_tabs: Vec::new(),
            budget: Duration::from_secs(1),
        };
        assert_eq!(hosts(true).untold(UnreadTabs::EndKnown), None);
        hosts(true)
            .sweep_roots(UnreadTabs::EndKnown)
            .await
            .expect("a covered tab whose process is known does not refuse the sweep");
        for (held, unread) in [
            (true, UnreadTabs::Refuse),
            (false, UnreadTabs::EndKnown),
            (false, UnreadTabs::Refuse),
        ] {
            let refused = hosts(held).untold(unread);
            let why = match (unread, refused) {
                (UnreadTabs::Refuse, Some(Untold::Retryable(why)))
                | (UnreadTabs::EndKnown, Some(Untold::Standing(why))) => why,
                (_, other) => panic!("held={held}, {unread:?}: {other:?}"),
            };
            assert!(why.contains("a terminal tab cannot be read"), "{why}");
            let refused = hosts(held).sweep_roots(unread).await.map(drop);
            assert!(
                refused
                    .as_ref()
                    .is_err_and(|why| why.to_string().contains("a terminal tab cannot be read")),
                "held={held}, {unread:?}: the sweep refuses too: {refused:?}"
            );
        }
    }

    /// A placeholder can regain its number after another tab has taken
    /// it. Delete must name the newer tab by its displayed number even
    /// though it keeps the placeholder in a separate list. A tab hidden
    /// during cleanup doesn't get a place in the strip.
    #[farhelm_testtrace::test]
    async fn a_delete_refusal_names_the_duplicate_as_the_strip_does() {
        use crate::hosts::Unavailability;
        let newer = HostTab {
            number: std::num::NonZeroU32::new(7),
            tab_id: "newer".into(),
            created_ns: 3,
            scoped: false,
            host: HostTerminal::unnamed_for_test(Unavailability::Busy),
            shell_reaped: false,
            end_failed: false,
            host_ended: false,
            failed_ends: 0,
            retry_at: None,
        };
        let older = HostTab {
            tab_id: "older".into(),
            created_ns: 2,
            host: HostTerminal::unavailable(
                std::path::Path::new("older.sock"),
                Unavailability::Busy,
                None,
            ),
            ..newer.clone()
        };
        let hidden = HostTab {
            tab_id: "hidden".into(),
            created_ns: 1,
            number: std::num::NonZeroU32::new(2),
            host_ended: true,
            ..newer.clone()
        };
        let mut hosts = SessionHosts {
            unrecorded_main_running: false,
            damaged: Vec::new(),
            session_id: "session".into(),
            hosts: Vec::new(),
            agent_hosts: Vec::new(),
            tabs: vec![hidden, newer],
            placeholder_tabs: vec![older],
            budget: Duration::from_secs(1),
        };
        assert!(hosts.tabs[0].finished());
        assert!(!hosts.tabs[1].finished());
        assert!(!hosts.placeholder_tabs[0].finished());
        let Some(Untold::Retryable(why)) = hosts.untold(UnreadTabs::Refuse) else {
            panic!("an unconfirmed Delete must refuse the unreadable tab");
        };
        assert!(why.contains("Terminal 2 cannot be read"), "{why}");
        assert!(!why.contains("newer"), "{why}");
        assert!(why.contains("(the terminal is busy)"), "{why}");
        let refusal = hosts
            .sweep_roots(UnreadTabs::Refuse)
            .await
            .map(drop)
            .expect_err("the sweep also refuses");
        assert!(
            refusal.to_string()
                == "Terminal 2 cannot be read (the terminal is busy) and its process is not known",
            "{refusal}"
        );
    }

    /// Knowing the process at a socket says nothing about consent to end
    /// it. Only a tab record and a warning covering tabs suffice (R-JTD92).
    /// Any listed tab brings up the warning. It still cannot authorize
    /// ending a hidden tab whose cleanup is pending, or the main program.
    #[farhelm_testtrace::test]
    async fn an_unreadable_record_needs_tab_consent_and_tab_provenance() {
        let peer = HostProcess::current(std::process::id()).expect("this process");
        let socket = PathBuf::from("recorded.sock");
        let mut hosts = SessionHosts {
            unrecorded_main_running: false,
            damaged: Vec::new(),
            session_id: uuid::Uuid::new_v4().to_string(),
            hosts: Vec::new(),
            agent_hosts: Vec::new(),
            tabs: Vec::new(),
            placeholder_tabs: vec![HostTab {
                number: None,
                tab_id: "listed".into(),
                created_ns: u64::MAX,
                scoped: false,
                host: HostTerminal::unavailable(&socket, crate::hosts::Unavailability::Busy, None),
                shell_reaped: false,
                end_failed: false,
                host_ended: false,
                failed_ends: 0,
                retry_at: None,
            }],
            budget: Duration::from_secs(1),
        };
        for id in ["listed", "unlisted"] {
            hosts.hosts = vec![RecordedHost::Unreadable {
                socket: socket.clone(),
                peer,
                tab_id: Some(id.into()),
                problem: None,
                why: "busy".into(),
            }];
            assert_eq!(hosts.untold(UnreadTabs::EndKnown), None);
            assert!(
                matches!(hosts.untold(UnreadTabs::Refuse), Some(Untold::Retryable(why)) if why.contains("terminal tab"))
            );
        }
        let mut hidden = hosts.placeholder_tabs.pop().unwrap();
        assert!(
            matches!(hosts.untold(UnreadTabs::Refuse), Some(Untold::Standing(why)) if why.contains("never finished opening"))
        );
        hidden.host = HostTerminal::gone(&socket, None);
        hidden.tab_id = "unlisted".into();
        assert!(hidden.host.is_startup_placeholder() && hidden.finished());
        hosts.placeholder_tabs.push(hidden);
        for policy in [UnreadTabs::Refuse, UnreadTabs::EndKnown] {
            assert!(
                matches!(hosts.untold(policy), Some(Untold::Retryable(why)) if why.contains("lost its connection") && why.contains("whether its shell is still running"))
            );
        }
        hosts.hosts = vec![RecordedHost::Unreadable {
            socket: socket.clone(),
            peer,
            tab_id: None,
            problem: None,
            why: "busy".into(),
        }];
        for policy in [UnreadTabs::Refuse, UnreadTabs::EndKnown] {
            let Some(Untold::Standing(why)) = hosts.untold(policy) else {
                panic!("an unreadable main terminal must refuse {policy:?}");
            };
            assert!(why.contains("main program"), "{why}");
            assert_eq!(
                why.contains("terminal tab"),
                policy == UnreadTabs::Refuse,
                "{why}"
            );
        }
        hosts.hosts.clear();
        let problem =
            crate::direct_agent::runtime::agent_connect_problem(&ConnectError::Unavailable {
                reason: crate::hosts::Unavailable::NotAccepting,
                peer: Some(peer),
            });
        hosts.agent_hosts.push(RecordedAgentHost::Unreadable {
            socket,
            peer,
            why: problem.clone(),
        });
        for policy in [UnreadTabs::Refuse, UnreadTabs::EndKnown] {
            assert!(
                matches!(hosts.untold(policy), Some(Untold::Standing(why)) if why.contains("whether this session's agent is still running") && why.contains(&problem))
            );
        }
    }

    /// The agent and terminal should describe the same observation.
    /// Neither a timeout nor an I/O error identifies a possible helper.
    #[farhelm_testtrace::test]
    fn only_a_candidate_justifies_mentioning_a_helper() {
        use crate::hosts::{Unavailability, Unavailable};
        let problem = Unavailable::NotAccepting.to_string();
        assert_eq!(
            problem,
            Unavailability::Connect(Unavailable::NotAccepting).tab_problem()
        );
        assert!(
            problem.contains("helper process appeared to be running")
                && problem.contains("wasn't accepting connections")
        );
        for reason in [Unavailable::Timeout, Unavailable::Io("failed".into())] {
            assert!(!reason.to_string().contains("helper"));
            assert!(
                !Unavailability::Connect(reason)
                    .tab_problem()
                    .contains("helper")
            );
        }
    }

    /// Consent to close tabs cannot make up for a missing peer identity.
    /// Reject the record before it reaches either Delete policy.
    #[farhelm_testtrace::test]
    async fn an_unanswered_tab_record_requires_a_process() {
        let error = classify(
            RecordFor::Session("session"),
            std::path::Path::new("session.tab-t1.host"),
            PathBuf::from("recorded.sock"),
            AtRecordedSocket::NoAnswer(ConnectError::Busy { peer: None }),
        )
        .await
        .expect_err("no candidate to verify");
        assert!(
            error.to_string().contains("process is not known"),
            "{error}"
        );
    }

    /// Close has only the old adoption failure to go on unless a fresh
    /// version mismatch survives the refusal for lack of a known process.
    #[farhelm_testtrace::test]
    async fn a_newer_protocol_survives_a_missing_peer() {
        use crate::hosts::{Unavailability, Unavailable};
        let version = terminal_host::protocol::PROTOCOL_VERSION + 1;
        let error = classify(
            RecordFor::Tab("session", "t1"),
            std::path::Path::new("session.tab-t1.host"),
            PathBuf::from("recorded.sock"),
            AtRecordedSocket::NoAnswer(ConnectError::Unavailable {
                reason: Unavailable::UnsupportedVersion(version),
                peer: None,
            }),
        )
        .await
        .expect_err("no candidate to verify");
        assert!(format!("{error:#}").contains("process is not known"));
        assert!(
            error
                .downcast_ref::<Unavailability>()
                .is_some_and(Unavailability::is_from_newer_version)
        );
    }

    /// The bounded join reports what finished and gives up on the rest at
    /// its deadline.
    ///
    /// Why: Delete's host ending must return within its budget even when
    /// one host's end never finishes, and must still report the ones that
    /// did. Spec: of a future that finishes at once and one that never does,
    /// joined until a deadline 50 ms away, the first's output is `Some` and
    /// the second's `None`, and the join returns.
    #[farhelm_testtrace::test]
    async fn the_bounded_join_gives_up_at_its_deadline() {
        let futures: Vec<Pin<Box<dyn Future<Output = u8> + Send>>> =
            vec![Box::pin(async { 1 }), Box::pin(std::future::pending())];
        let deadline = tokio::time::Instant::now() + Duration::from_millis(50);
        let outputs = tokio::time::timeout(Duration::from_secs(10), join_until(futures, deadline))
            .await
            .expect("the join returns at its deadline");
        assert_eq!(outputs, vec![Some(1), None]);
    }
}
