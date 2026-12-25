//! Portable process-table reads for lifecycle sweeps and hook attribution.
//!
//! `service::sweep` owns every DECISION a stop, delete, or close makes: the
//! PPID closure, the environment-marker union that finds reparented
//! daemons, start-time validation against pid reuse, the
//! SIGTERM/SIGSTOP-quiesce/SIGKILL escalation, and the confirm-gone poll.
//! None of that is platform-specific. The original sweep needs three reads:
//!
//! 1. every process this host shows, with its parent and its start time, and
//!    which of them belong to other users ([`listing`]; [`snapshot`] is the
//!    same without those);
//! 2. one pid's parent, start time, and whether it has become a zombie
//!    ([`read_process`]);
//! 3. one pid's exec-time environment ([`read_environ`]).
//!
//! Keeping platform reads separate is the point. Hook attribution additionally
//! inspects native executable identity through the same platform boundary.
//! Linux and macOS share the same portable sweep decisions. Confirmed
//! Linux scopes can replace that sweep; this module remains the fallback
//! for unscoped or unconfirmed cleanup on either platform. Until this
//! module existed the sweep read `/proc` inline, so on
//! macOS every enumeration failed with "reading /proc: No such file or
//! directory" and, since the sweep fails CLOSED by design, stop and delete
//! failed with it (the old spec recorded the Mac variant as deferred; this
//! is it).
//!
//! # Contracts that hold on every platform
//!
//! **Start time is an opaque identity token, never a timestamp.** Linux
//! reports jiffies since boot (`/proc/<pid>/stat` field 22); macOS reports
//! the process's start `timeval` folded to whole microseconds. Both are
//! injective and stable for the life of a process on one boot, which is
//! all the sweep needs — it only ever compares a value from this module
//! against ANOTHER value from this module for equality. Nothing may
//! subtract them, order them, compare them across a reboot, or read a wall
//! clock out of them. The one property the platforms must genuinely share
//! is that [`listing`] and [`read_process`] derive the value the SAME way,
//! since pid-reuse detection compares one against the other.
//!
//! **The environment is the exec-time environment, and only that.** On
//! Linux that is `/proc/<pid>/environ`; on macOS it is the environment
//! region of `KERN_PROCARGS2`, with the argv region deliberately excluded
//! (see `parse_procargs2`). A process can be claimed by a sweep only for
//! what its parent handed it at exec, never for text it happens to have on
//! its command line. NOTE: macOS 26+ withholds that region entirely for
//! Apple platform binaries — see [`read_environ`] for the observation and
//! what it costs the caller.
//!
//! **Unreadable is not an error for environments, and IS one for
//! everything else.** A foreign-uid or hardened process makes its
//! environment unreadable as a matter of routine, so [`read_environ`]
//! answers `None` and the sweep reads that as "carries no marker" — the
//! safe direction, since a sweep never signals a process it could not
//! identify. Enumeration is the opposite: [`listing`] returning `Err`
//! rather than an empty map is what stops a host where the process table
//! cannot be read at all from reporting a falsely-clean sweep.

use std::collections::{HashMap, HashSet};

// Each integrated kind's corridor over a walked chain (which processes may
// sit between a hook and the agent's foreground process, and which one is
// the emitter) lives in its own file; the walk, the shared trampoline and
// runtime rules, and the platform reads stay here.
mod grok;
mod omp;
mod positional;
pub(crate) use grok::grok_corridor;
pub(crate) use omp::omp_corridor;
pub(crate) use positional::{PositionalReporter, positional_corridor};
#[cfg(test)]
fn claude_corridor(chain: &[ChainLink]) -> Result<positional::PositionalAttribution, String> {
    positional_corridor(chain, PositionalReporter::BuiltIn)
}

/// The only distinction the sweep draws between one live process and
/// another.
///
/// A zombie has already exited and is merely waiting for an ancestor to
/// reap it. Nothing this supervisor does can force that reap, and a zombie
/// cannot run code, so the sweep's confirmation step (`service::sweep`) counts
/// one as gone; treating it as still-alive would fail a stop for a reason
/// no amount of signaling could ever fix. Everything that is not a zombie
/// — running, sleeping, stopped, traced — is [`ProcessState::Running`],
/// because the sweep has no use for the difference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ProcessState {
    /// Alive as far as this sweep cares: it may still execute code.
    Running,
    /// Exited, not yet reaped. Counts as gone.
    Zombie,
}

/// What one walk of the process table yields: pid → (ppid, start time).
///
/// A map rather than a list because the sweep's PPID closure is a
/// repeated "is this pid's parent already in the found set" question, and
/// a pair rather than a struct because these two numbers travel together
/// through the whole sweep and neither means anything without the other —
/// a ppid names an edge to walk, a start time names the identity that
/// makes acting on that pid later safe.
pub(crate) type ProcessTable = HashMap<u32, (u32, u64)>;

/// One full walk of the process table, as [`listing`] returns it.
#[derive(Debug, Default)]
pub(crate) struct ProcessListing {
    /// Every process whose row could be read, whoever runs it.
    pub(crate) table: ProcessTable,
    /// The processes in `table` that do not belong to this euid.
    ///
    /// Mostly other users'. On Linux this goes by who owns the `/proc`
    /// entry, so it also holds this user's own processes that the kernel
    /// shows as root's (a non-dumpable one, or one that exec'd a setuid
    /// program), which this user may still be allowed to signal. So it says
    /// whose environment is not worth reading, never who can be killed.
    pub(crate) others: HashSet<u32>,
    /// What went wrong with single processes of this user. An unreadable
    /// row of another user is an ordinary restriction and never lands here.
    pub(crate) soft_errors: Vec<String>,
}

/// Every process this host shows this supervisor, those of other users
/// included and named.
///
/// The sweep needs the others for two things. A session's tree can run
/// through one (`sudo`, and below it processes of this user again), so
/// leaving their rows out would hide everything under them. And one that
/// outlives a sweep is the evidence that the cleanup is not complete, though
/// this supervisor cannot end it. [`snapshot`] is for callers that only look
/// for processes of their own.
///
/// Fails closed. A problem that prevents the walk from happening AT ALL
/// (no `/proc` to open, a `sysctl` that refuses) is `Err`, never an empty
/// map: reporting "found nothing" when nothing was ever looked at is
/// precisely the failure mode the sweep exists to avoid, so the caller
/// must be able to tell "the tree is clean" from "the tree was never
/// examined". A walk that ran but did not see this supervisor's own
/// process (an empty `/proc`, a zero-size `sysctl` answer) is `Err` for the
/// same reason: the caller is always in its own table, so a table without
/// it was not really read. A problem confined to ONE process (an unreadable
/// row on Linux) lands in [`ProcessListing::soft_errors`] instead, so a
/// single odd process does not blind the scan to every other one.
///
/// A Linux host mounted with `hidepid` hides other users' rows. They are
/// then missing here without an error, since every unrelated process on the
/// machine would report one; that the sweep cannot see a `sudo` on such a
/// host is an accepted gap (R-TMNM3).
///
/// This is a plain sequential scan, not an atomic snapshot: a fork racing
/// the walk may or may not appear, and (in principle) a pid may exit and
/// be recycled while the walk is still running. That is not fixed here and
/// cannot be. The sweep compensates by re-reading both endpoints before
/// following snapshot PPID edges, re-walking between signal phases, and
/// re-checking each chosen process at the moment of signaling.
pub(crate) fn listing() -> Result<ProcessListing, String> {
    require_own_row(imp::listing()?, std::process::id())
}

/// [`listing`] without the processes of other users: pid → (ppid, start
/// time), plus the soft per-process errors.
///
/// For a caller that looks for a process of its own, such as the one serving
/// a socket (`hosts::process::socket_process`), and has nothing to conclude
/// from anybody else's.
pub(crate) fn snapshot() -> Result<(ProcessTable, Vec<String>), String> {
    let ProcessListing {
        mut table,
        others,
        soft_errors,
    } = listing()?;
    table.retain(|pid, _| !others.contains(pid));
    Ok((table, soft_errors))
}

/// The self-witness check behind [`listing`]: a listing that does not show
/// `own_pid` as this user's is an error, anything else passes through
/// unchanged.
///
/// Only presence is checked, deliberately. This catches a walk that came
/// back empty or truncated without failing; it is not a general test of
/// whether every process was visible, and a process that hides from the
/// walk while this supervisor's own row is present is out of its scope.
/// Pure over its inputs so the refusal is testable without a broken
/// process table.
///
/// On Linux a `/proc` entry counts as this user's when this euid owns it, and
/// the kernel shows a non-dumpable process's entry as root's. A supervisor
/// made non-dumpable (`PR_SET_DUMPABLE` 0, as some hardening does) would
/// therefore fail every walk here, and Stop and Delete of a session without
/// a systemd scope would be unconfirmed.
///
/// The first few of the walk's per-process errors, and how many there were,
/// are carried into the refusal, since one of them is usually why this
/// supervisor's row was missing.
fn require_own_row(listing: ProcessListing, own_pid: u32) -> Result<ProcessListing, String> {
    if !listing.table.contains_key(&own_pid) || listing.others.contains(&own_pid) {
        let soft_errors = &listing.soft_errors;
        let mut message = format!(
            "the process table walk did not include this supervisor (pid {own_pid}), so it cannot \
             be trusted to show the processes it is meant to find"
        );
        // A few examples and a count, not the whole list: a policy that denies
        // every read yields one error per process this user owns, and the
        // sweep's own report is bounded.
        if !soft_errors.is_empty() {
            message.push_str("; errors during the walk: ");
            message.push_str(&soft_errors[..soft_errors.len().min(3)].join("; "));
            if soft_errors.len() > 3 {
                message.push_str(&format!("; and {} more", soft_errors.len() - 3));
            }
        }
        return Err(message);
    }
    Ok(listing)
}

/// One process's `(ppid, start time, state)`, or `Ok(None)` when it is gone
/// or, on Linux, when a failed read finds that the pid now belongs to another
/// uid.
///
/// Both `Ok(None)` cases mean there is no process identity this sweep may act
/// on, so neither is worth reporting. Everything else that goes wrong — a
/// permission error for a pid this supervisor is still supposed to own, a
/// malformed row, a syscall failure that is not "no such process" — comes
/// back as `Err` rather than being folded into "gone". That direction is
/// load-bearing throughout the sweep: ancestry expansion must report an
/// unreadable candidate, `signal_validated` must not silently skip one, and
/// `confirm_gone` must not count an unreadable survivor as confirmed dead.
pub(crate) fn read_process(pid: u32) -> Result<Option<(u32, u64, ProcessState)>, String> {
    imp::read_process(pid)
}

/// Whether the process `pid` started at `start` has finished exiting: no
/// thread of it can still run, so everything it held (descriptors, the
/// locks and listening sockets behind them) has been let go.
///
/// [`read_process`] alone cannot say this on Linux. It reads the thread
/// group leader, which can show as a zombie as soon as the main thread has
/// exited, while the process's other threads are still on their way out
/// and the descriptor table they share stays open until the last of them
/// has closed it. Any exit can pass through that state, a kill or an
/// orderly one; a supervisor in it still holds its state directory's lock
/// and its socket, and a successor started then finds both taken. So on
/// Linux this also requires the process's thread count to be down to the
/// zombie leader alone. On macOS the kernel closes a process's descriptors
/// before it marks the process a zombie (XNU's `proc_exit` in
/// `bsd/kern/kern_exit.c`, read from source, not observed), so a zombie
/// there has already let go of everything and this adds nothing to
/// [`read_process`].
///
/// "Finished" is about the process's own threads only: a child it forked
/// and that has not exec'd yet can still hold copies of its descriptors
/// for a moment, and a finished process can still be an unreaped zombie.
///
/// A process that is gone, or whose pid now names another process (another
/// start identity), has finished exiting. A process that could not be read
/// is an error, never "finished", for the reason [`read_process`] gives.
pub(crate) fn finished_exiting(pid: u32, start: u64) -> Result<bool, String> {
    imp::finished_exiting(pid, start)
}

/// One process's exec-time environment as the kernel's own
/// NUL-delimited `KEY=VALUE\0KEY=VALUE\0...` block, or `None` when it
/// cannot be read.
///
/// There is deliberately no error channel. Every way this can fail —
/// the process exited, it belongs to another user, it is non-dumpable
/// (`PR_SET_DUMPABLE(0)`, or any setuid exec, which clears dumpability),
/// macOS refuses `KERN_PROCARGS2` for a process this one does not own — is
/// routine for a scan that sweeps every process on the host, and all of
/// them mean the same thing to the caller: no marker could be read here,
/// so this process is not claimed. That is the SAFE direction (a sweep
/// never signals what it could not identify) and it is also the accepted
/// residual documented on `sweep::environ_markers_of`: an
/// environment-scrubbing descendant escapes the marker scan, and only a
/// cgroup can close that.
///
/// One macOS-specific answer shape callers must know about: for an Apple
/// PLATFORM binary, macOS 26+ answers `Some` with the environment region
/// simply ABSENT (argv-only, even for a same-uid direct child — observed
/// on macOS 26.5.1, where `/bin/sleep` answered 29 bytes from a megabyte
/// buffer while a locally built child answered in full). To this module
/// that is indistinguishable from a genuinely empty environment, so it is
/// NOT collapsed to `None`; it surfaces as "no marker", and the residual
/// it creates for the sweep is documented where the sweep reasons about
/// residuals. The test pinning the behavior is
/// `a_platform_binary_childs_environment_is_withheld_on_modern_macos`.
pub(crate) fn read_environ(pid: u32) -> Option<Vec<u8>> {
    imp::read_environ(pid)
}

/// The executable a live process runs, as the kernel reports it.
///
/// For checking that a process recorded as running some program still runs
/// it, rather than having exec'd something else under the same pid and
/// start identity. `path` is the image's path (on Linux without procfs's
/// ` (deleted)` mark, which appears once the file at that path has been
/// replaced). `file` is the running image's own device and inode where the
/// platform offers it cheaply: Linux does (`/proc/<pid>/exe` stays bound to
/// the exec'd file even after its path is reused), macOS does not, so there
/// it is `None` and only the path can be compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProcessImage {
    pub(crate) path: std::path::PathBuf,
    pub(crate) file: Option<(u64, u64)>,
}

/// Read `pid`'s [`ProcessImage`]. An unreadable image (the process exited,
/// belongs to another user, or is not dumpable) is an error: callers
/// re-read the process to tell "gone" from "could not look".
pub(crate) fn process_image(pid: u32) -> Result<ProcessImage, String> {
    use std::os::unix::ffi::OsStrExt as _;
    let bytes = imp::process_exe(pid)?;
    let bytes = bytes.strip_suffix(b" (deleted)").unwrap_or(&bytes);
    let path = std::path::PathBuf::from(std::ffi::OsStr::from_bytes(bytes));
    #[cfg(target_os = "linux")]
    let file = {
        use std::os::unix::fs::MetadataExt as _;
        let metadata = std::fs::metadata(format!("/proc/{pid}/exe"))
            .map_err(|error| format!("reading process {pid} executable identity: {error}"))?;
        Some((metadata.dev(), metadata.ino()))
    };
    #[cfg(not(target_os = "linux"))]
    let file = None;
    Ok(ProcessImage { path, file })
}

/// A PID paired with the kernel token that distinguishes it from PID reuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ProcessIdentity {
    pub(crate) pid: u32,
    pub(crate) start: u64,
}

impl ProcessIdentity {
    pub(crate) fn read(pid: u32) -> Option<Self> {
        match read_process(pid).ok()? {
            Some((_, start, ProcessState::Running)) => Some(Self { pid, start }),
            _ => None,
        }
    }
}

/// How far up one attribution may climb: the terminal root must be reachable
/// within this many live edges, or the ancestry is too deep to be the
/// foreground runtime's (and the walk refuses rather than sampling it).
pub(crate) const MAX_ATTRIBUTION_ANCESTORS: usize = 64;

/// Per-process command-line evidence budget. A process whose argv cannot
/// be captured completely within this bound contributes NO argv evidence
/// (`None`) rather than a truncated prefix a later proof could mistake
/// for the whole command line; the walk itself continues, because the
/// runtime decision for current kinds rests on the image, not the args.
/// (A recorded chain read back from a file that carries such a link anyway
/// is refused at anchoring; see [`anchor_chain`].)
pub(crate) const MAX_ARGV_BYTES_PER_PROCESS: usize = 64 * 1024;

/// Whole-walk command-line budget. Unlike the per-process bound this one
/// refuses the walk: megabytes of argv across the ancestry is not a
/// foreground runtime, it is a denial-of-observation, and accepting the
/// report without the evidence would bless exactly the gap the caps
/// exist to close.
pub(crate) const MAX_ARGV_BYTES_PER_WALK: usize = 1024 * 1024;

/// One edge of an attribution chain: the process, its parent, the kernel
/// start token distinguishing it from PID reuse, and the image, argv and
/// working-directory evidence captured while the edge was observed.
///
/// `exe` is REQUIRED, with one exception: an unreadable image ends collection
/// at that link, and the chain carries no edge for it unless its command line
/// is a terminal host's. A host's link is kept with an empty `exe`, because a
/// session that lost its terminal is recognized by that command line
/// ([`anchor_below_host`]). The per-kind proofs never read it, since it is
/// above the terminal root, and an empty image matches none of them. `argv`
/// is `None` whenever that process's command line was unreadable or exceeded
/// its per-process bound (see the constants above for why those differ).
/// `cwd` exists for OMP alone: a Bun runtime may name its entry point
/// relative to its own working directory, and resolving that spelling must
/// not need the process to still be alive. It is `None` wherever the
/// platform offers no read (macOS) or the read failed.
#[derive(Debug, Clone)]
pub(crate) struct ChainLink {
    pub(crate) pid: u32,
    pub(crate) ppid: u32,
    pub(crate) start: u64,
    pub(crate) exe: Vec<u8>,
    pub(crate) argv: Option<Vec<Vec<u8>>>,
    pub(crate) cwd: Option<Vec<u8>>,
}

/// The command-line evidence for one process, bounded per
/// [`MAX_ARGV_BYTES_PER_PROCESS`]. Linux reads `/proc/<pid>/cmdline`;
/// macOS re-reads the `KERN_PROCARGS2` buffer the environ reader
/// fetches and parses out the argv region instead of the environ one.
/// Every failure — gone, foreign uid, non-dumpable, truncated,
/// over-budget — collapses to `None`: missing argv evidence is a fact
/// the per-kind proof interprets, never a walk failure by itself.
pub(crate) fn read_process_argv(pid: u32) -> Option<Vec<Vec<u8>>> {
    imp::read_process_argv(pid)
}

/// Refuse a chain whose command-line evidence totals past
/// [`MAX_ARGV_BYTES_PER_WALK`]. Re-checked over the anchored slice rather
/// than trusted from collection's own running count, because an anchored
/// chain may come from a report file rather than from [`collect_ancestry`],
/// and the bound must hold over the evidence the corridors actually read.
fn check_walk_argv_budget(chain: &[ChainLink]) -> Result<(), String> {
    if chain.iter().map(link_argv_bytes).sum::<usize>() > MAX_ARGV_BYTES_PER_WALK {
        return Err(WALK_BUDGET_EXCEEDED.to_string());
    }
    Ok(())
}

/// The refusal for a chain that never reaches the session's terminal root
/// process.
const NOT_ATTRIBUTABLE: &str =
    "the hook cannot be attributed to this session's terminal root process";

/// [`NOT_ATTRIBUTABLE`], with why collection stopped as context when it gave a
/// reason. Collection rarely reaches the top on its own: it usually stops at
/// an ancestor it may not read (pid 1, for one), so its reason is context for
/// the refusal, never the refusal itself.
fn not_attributable(ended: Option<&str>) -> String {
    match ended {
        Some(ended) => format!("{NOT_ATTRIBUTABLE} (ancestry collection stopped: {ended})"),
        None => NOT_ATTRIBUTABLE.to_string(),
    }
}

/// The refusal both walk-budget checks give.
const WALK_BUDGET_EXCEEDED: &str =
    "the hook ancestry's command lines exceed the attribution budget";

/// Command-line bytes one link carries, the unit both argv budgets are
/// stated in.
fn link_argv_bytes(link: &ChainLink) -> usize {
    link.argv.iter().flatten().map(Vec::len).sum()
}

/// Where an attribution chain must end: the root process of the session's
/// own terminal (its terminal host's child).
///
/// `start` is the root process's kernel start token while it is alive, and
/// `None` once it has exited but the terminal is still there (a host whose
/// child exited before its runtime pinned it): a dead process has no start
/// token left to read, so only its pid can be compared. Every launch runs a new
/// root process, which is what ties a chain to the launch it was collected
/// under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TerminalAnchor {
    pub(crate) pid: u32,
    pub(crate) start: Option<u64>,
}

/// A reporting process's collected ancestry, and why collection stopped
/// where it did.
///
/// `ended` is the reason collection stopped before running out of parents
/// (an exited or unreadable process, an image that could not be read, a
/// process that changed while it was observed, the walk budget), or `None`
/// when it simply reached the top. It matters only when the terminal root turns out
/// not to be in `links`: then it, rather than a generic "not attributable",
/// is the honest refusal, since it says why the chain never got that far.
#[derive(Debug, Clone)]
pub(crate) struct Ancestry {
    pub(crate) links: Vec<ChainLink>,
    pub(crate) ended: Option<String>,
}

/// Collect the ancestry of a reporting process, starting with the process
/// itself, capturing image and argv evidence per edge (and the working
/// directory of the interpreters whose entry point OMP attribution resolves).
///
/// This is the first half of attribution, and it decides NOTHING about
/// sessions or vendors: it does not know which terminal root it should reach, so it
/// climbs until the ancestry ends (a parent of 0, a loop), until a process is
/// gone or its image unreadable, until [`MAX_ATTRIBUTION_ANCESTORS`] edges,
/// or until the next edge's argv would push the chain past
/// [`MAX_ARGV_BYTES_PER_WALK`]. Each of those ends the chain rather than
/// failing it, because the terminal root may well lie below that point;
/// [`anchor_chain`] is what refuses a chain that never reached it, citing
/// [`Ancestry::ended`]. The one hard failure is the reporter itself: it must
/// be live, readable, and still carry the start token the caller observed.
///
/// A terminal host whose image can't be read still gets a link, with an empty
/// image, before collection stops there. The host outlives an update that
/// replaces Farhelm's program file, and macOS is expected to answer no path
/// for a running program whose file is gone (`proc_pidpath`; not tested).
/// Without that link, a report whose session has lost its terminal could no
/// longer be tied to its launch ([`anchor_below_host`]).
///
/// Collection reads every ancestor up to where it stops, including ones far
/// above the session's terminal (its terminal host, the service manager). Those reads cost a
/// handful of `/proc` reads per hook; argv is read from each, and a process
/// whose memory map is wedged could slow that read, which is accepted as
/// the price of not needing to know the terminal root.
///
/// Before returning, every collected edge and image is re-read, and the chain
/// is cut just below the first link that no longer matches. A process that
/// exec'd or exited between its observation and the re-read is no longer the
/// process the chain describes, so neither it nor anything above it is handed
/// on as evidence. Cutting rather than failing keeps a change far above the
/// terminal root from refusing a report whose own corridor is intact, while a
/// change at or below the terminal root drops it from the chain, which
/// [`anchor_chain`] refuses. A changed reporter fails outright. Argv and working directory are
/// per-observation evidence, not identity, so they are not compared.
pub(crate) fn collect_ancestry(reporter: ProcessIdentity) -> Result<Ancestry, String> {
    collect_ancestry_with(reporter, imp::process_exe)
}

/// [`collect_ancestry`], with `read_exe` reading each process's image. A
/// parameter because no test can make the image of a live process of its own
/// user unreadable.
fn collect_ancestry_with(
    reporter: ProcessIdentity,
    read_exe: impl Fn(u32) -> Result<Vec<u8>, String>,
) -> Result<Ancestry, String> {
    let mut chain: Vec<ChainLink> = Vec::with_capacity(8);
    let mut ended = None;
    let mut pid = reporter.pid;
    let mut argv_total = 0usize;
    for _ in 0..MAX_ATTRIBUTION_ANCESTORS {
        let (parent, start) = match read_process(pid) {
            Ok(Some((parent, start, ProcessState::Running))) => (parent, start),
            Err(error) if !chain.is_empty() => {
                ended = Some(error);
                break;
            }
            Err(error) => return Err(error),
            Ok(_) if chain.is_empty() => {
                return Err("the hook ancestry is no longer live".to_string());
            }
            Ok(_) => {
                ended = Some("the hook ancestry is no longer live".to_string());
                break;
            }
        };
        if chain.is_empty() && start != reporter.start {
            return Err("the hook connection's process identity changed".to_string());
        }
        let exe = match read_exe(pid) {
            Ok(exe) => Some(exe),
            Err(error) if chain.is_empty() => return Err(error),
            Err(error) => {
                ended = Some(error);
                None
            }
        };
        let argv = read_process_argv(pid);
        // Only a terminal host is worth a link without an image: the anchor
        // of a session that lost its terminal needs its command line.
        if exe.is_none()
            && !argv
                .as_deref()
                .is_some_and(|argv| crate::hosts::process::host_socket(argv).is_some())
        {
            break;
        }
        let exe = exe.unwrap_or_default();
        let link_argv: usize = argv.iter().flatten().map(Vec::len).sum();
        if argv_total + link_argv > MAX_ARGV_BYTES_PER_WALK {
            ended = Some(WALK_BUDGET_EXCEEDED.to_string());
            break;
        }
        argv_total += link_argv;
        // Only an interpreter's entry point is ever resolved against its
        // working directory (OMP under Bun, and Node to name the unsupported
        // shape), so only those links record one: a report file then carries
        // no other process's directory.
        let cwd = (omp::is_bun_image(&exe) || omp::is_node_image(&exe))
            .then(|| imp::process_cwd(pid))
            .flatten();
        chain.push(ChainLink {
            pid,
            ppid: parent,
            start,
            exe,
            argv,
            cwd,
        });
        // `ended` is set here only for a host whose image could not be read,
        // which is where collection stops.
        if ended.is_some() || parent == 0 || chain.iter().any(|link| link.pid == parent) {
            break;
        }
        pid = parent;
    }
    let unchanged = unchanged_prefix(&chain, |link| {
        read_process(link.pid).ok().flatten()
            == Some((link.ppid, link.start, ProcessState::Running))
            // An image that still can't be read is the empty one recorded for it.
            && read_exe(link.pid).unwrap_or_default() == link.exe
    });
    if unchanged == 0 {
        return Err("the hook ancestry changed during attribution".to_string());
    }
    if unchanged < chain.len() {
        chain.truncate(unchanged);
        ended = Some("the hook ancestry changed during attribution".to_string());
    }
    Ok(Ancestry {
        links: chain,
        ended,
    })
}

/// How many links, from the reporter up, still pass `still_same`: the
/// length collection may keep. Separate from the live re-read so the cut is
/// testable without processes that change on cue.
fn unchanged_prefix(chain: &[ChainLink], still_same: impl Fn(&ChainLink) -> bool) -> usize {
    chain.iter().take_while(|link| still_same(link)).count()
}

/// Cut a collected chain at the session's terminal root process: the second
/// half of attribution, and the part that ties the chain to one launch.
///
/// The returned slice runs from the reporter up to and including the root
/// link, the shape every per-kind corridor reads (reporter first, root anchor
/// last). The root process must appear in the chain with the anchor's pid and,
/// when the anchor carries one, its start token; a chain that never reached it
/// — too deep, broken by an unreadable process, or collected under another
/// launch's root process — refuses, naming `ended` as context when collection gave
/// one.
///
/// The chain may come from a report file, so the kept slice is checked for
/// the shape collection guarantees and the corridors rely on: each link the
/// child of the one above it (Claude's corridor is positional), no pid twice,
/// at most [`MAX_ATTRIBUTION_ANCESTORS`] links, no link over the per-process
/// argv budget, and the walk budget over the whole slice. Evidence above the
/// terminal root never counts against a report. A recorded link over the per-process
/// budget refuses rather than counting as missing evidence: collection never
/// produces one, so it can only come from a file this build did not write.
pub(crate) fn anchor_chain<'c>(
    chain: &'c [ChainLink],
    ended: Option<&str>,
    root: TerminalAnchor,
) -> Result<&'c [ChainLink], String> {
    let index = chain
        .iter()
        .take(MAX_ATTRIBUTION_ANCESTORS)
        .position(|link| link.pid == root.pid && root.start.is_none_or(|start| link.start == start))
        .ok_or_else(|| not_attributable(ended))?;
    let kept = &chain[..=index];
    let contiguous = kept.windows(2).all(|pair| pair[0].ppid == pair[1].pid);
    let distinct = kept
        .iter()
        .enumerate()
        .all(|(i, link)| kept[..i].iter().all(|earlier| earlier.pid != link.pid));
    if !contiguous || !distinct {
        return Err("the hook ancestry is not one unbroken chain of parents".to_string());
    }
    if kept
        .iter()
        .any(|link| link_argv_bytes(link) > MAX_ARGV_BYTES_PER_PROCESS)
    {
        return Err(
            "a command line in the hook ancestry exceeds the per-process evidence budget"
                .to_string(),
        );
    }
    check_walk_argv_budget(kept)?;
    Ok(kept)
}

/// The terminal root of a chain whose session holds no terminal, found from
/// the name of the socket its launch's host served: the link directly below
/// the first link, from the reporter up, whose command line names that socket.
///
/// A terminal the supervisor holds knows its root process itself. Once its
/// host is gone, the launch's socket name is all that is left, and it ties a
/// chain to that launch just as well: it is random and used for one launch. The
/// result goes to [`anchor_chain`], which checks everything below the host.
///
/// Refuses a chain without such a host, also when it holds the root process
/// but collection stopped below the host. Nothing then says which of its
/// links is the root.
pub(crate) fn anchor_below_host(
    chain: &[ChainLink],
    ended: Option<&str>,
    socket_name: &std::ffi::OsStr,
) -> Result<TerminalAnchor, String> {
    let host = chain.iter().position(|link| {
        link.argv
            .as_deref()
            .is_some_and(|argv| crate::hosts::process::may_name_socket(argv, socket_name))
    });
    host.and_then(|host| Some((&chain[host], chain.get(host.checked_sub(1)?)?)))
        // The chain may be file input, so the parent it claims is checked here;
        // `anchor_chain` never looks above the root it is given.
        .filter(|(host, root)| root.ppid == host.pid)
        .map(|(_, root)| TerminalAnchor {
            pid: root.pid,
            start: Some(root.start),
        })
        .ok_or_else(|| not_attributable(ended))
}

/// Whether raw argv spells the supported hook invocation: the installed
/// hook command's shape (`<farhelm> internal hook ...`), matched
/// syntactically, never by path — an upgraded supervisor must still
/// accept hooks installed by its predecessor, and the install path is
/// attacker-influenced anyway. `argv[0]` is the executable spelling
/// (anything); what matters is the verb sequence after it.
fn is_hook_invocation_argv(argv: &[Vec<u8>]) -> bool {
    matches!(argv, [_, internal, hook, ..] if internal == b"internal" && hook == b"hook")
}

/// Whether a `-c` command string carries executable shell syntax outside
/// string literals: separators and backgrounding (`;`, `&`), pipes
/// (`|`), grouping (`(`, `)`), redirections (`<`, `>`), substitution
/// (backquote, `$`), negation/history (`!`), comments (`#`), and line
/// breaks. Single quotes protect everything to the next `'`; double
/// quotes protect everything except a backslash escape; elsewhere a
/// backslash escapes the next character (including a newline
/// continuation). Metacharacters inside literals — notably inside a
/// quoted executable path — are path characters, not syntax, and pass.
///
/// The word splitter alone cannot carry the trampoline contract: it has
/// no operator recognition, so `<hook> <payload>; printf done` splits
/// with the hook in the first three words and looks like the supported
/// command while the shell runs a redirection and a second command.
fn has_unquoted_shell_syntax(command: &str) -> bool {
    enum Quote {
        None,
        Single,
        Double,
    }
    let mut quote = Quote::None;
    let mut chars = command.chars();
    while let Some(next) = chars.next() {
        match quote {
            Quote::Single => {
                if next == '\'' {
                    quote = Quote::None;
                }
            }
            Quote::Double => {
                if next == '\\' {
                    chars.next();
                } else if next == '"' {
                    quote = Quote::None;
                } else if next == '$' || next == '`' {
                    // Expansions stay live inside double quotes: a quoted
                    // `"$(evil)"` still executes, unlike single quotes.
                    return true;
                }
            }
            Quote::None => match next {
                '\'' => quote = Quote::Single,
                '"' => quote = Quote::Double,
                '\\' => {
                    chars.next();
                }
                ';' | '&' | '|' | '(' | ')' | '<' | '>' | '`' | '$' | '!' | '#' | '\n' | '\r' => {
                    return true;
                }
                _ => {}
            },
        }
    }
    false
}

/// A narrow trampoline: a POSIX shell directly invoking the supported hook
/// command and nothing else — the shape vendor hook runners produce
/// (`sh -c '<farhelm> internal hook ...'`). The command must be exactly
/// one simple command: any unquoted control operator, redirection,
/// substitution, or other executable shell syntax refuses, even when the
/// hook comes first. A positional corridor treats the first unskipped
/// process as the emitter. OMP still verifies its own launch shape.
///
/// Argv is self-reported by the intermediary, so this classifies honest
/// trampolines; it cannot unmask a descendant that forges the exact hook
/// shape. That forgery is outside the attribution model (inherited
/// credentials are not a same-user security boundary — see the module
/// docs). Positional callers protect the selection with the report pin
/// and any vendor record checks.
fn is_hook_trampoline(exe: &[u8], argv: &[Vec<u8>]) -> bool {
    let name = exe.rsplit(|byte| *byte == b'/').next().unwrap_or_default();
    if !matches!(name, b"sh" | b"bash" | b"dash") {
        return false;
    }
    let [_, flag, command] = argv else {
        return false;
    };
    if flag != b"-c" {
        return false;
    }
    let command = match std::str::from_utf8(command) {
        Ok(command) => command,
        Err(_) => return false,
    };
    if has_unquoted_shell_syntax(command) {
        return false;
    }
    // Real shell lexing, not a substring search: `evil; <hook>` and
    // `sh -c <script>` must not pass on the strength of mentioning the
    // hook somewhere in the command string.
    match shell_words::split(command) {
        Ok(words) => {
            matches!(words.as_slice(), [_, internal, hook, ..] if internal == "internal" && hook == "hook")
        }
        Err(_) => false,
    }
}

/// Whether raw `exe` bytes name another integrated agent runtime: a
/// session-hosting image other than the emitter this corridor counts.
/// Such an intermediary means the report traveled through a
/// different harness, and refuses with its own message so the diagnostic
/// names the mechanism rather than a generic unclassified intermediary.
///
/// The runtime names are the executable basenames that identify each
/// integrated kind (`agent_kind::executable_basename`), so a new kind is
/// recognized here as soon as it names its executable there.
fn is_other_session_runtime(exe: &[u8]) -> bool {
    let name = exe.rsplit(|byte| *byte == b'/').next().unwrap_or_default();
    farhelm_proto::AgentKind::ALL
        .iter()
        .filter_map(|kind| crate::agent_kind::executable_basename(*kind))
        .any(|runtime| runtime.as_bytes() == name)
}

/// Extract the environment region of a macOS `KERN_PROCARGS2` buffer,
/// re-joined as the NUL-delimited block [`read_environ`] promises.
///
/// # Why this excludes argv, and why that is load-bearing
///
/// `KERN_PROCARGS2` hands back one blob holding the exec path, the full
/// argv, AND the environment; `/proc/<pid>/environ` on Linux holds the
/// environment alone. The platforms MUST agree that only what a process
/// was exec'd with in its envp can claim it for a kill sweep, because argv
/// is trivially attacker- and accident-controlled from outside: a user
/// running `grep FARHELM_SESSION_ID=<id> ...`, or an editor opening a file
/// whose name contains the marker text, would otherwise be swept up and
/// SIGKILLed by that session's stop. So the argv region is parsed only to
/// be skipped over.
///
/// # The layout, and what this tolerates
///
/// `[argc: i32 native-endian][exec path\0][\0 padding][argv[0]\0 ...
/// argv[argc-1]\0][env\0 ...]`. The padding after the exec path is
/// alignment slack the kernel inserts, so it is skipped before argv is
/// counted — miscounting there would slide the argv/env boundary and let
/// command-line bytes into the result, which is the one outcome this
/// function must never produce. The environment region ends at the first
/// EMPTY entry or at the end of the buffer; a trailing entry with no
/// terminating NUL (a truncated read) is dropped rather than guessed at.
///
/// The tail of that region may also contain the kernel's "apple" strings
/// (`executable_path=`, `ptr_munge=`, `stack_guard=`, ...), which are not
/// environment variables but are shaped like them. They are harmless
/// passengers: marker matching is by complete, exact NUL-delimited entry,
/// and none of those keys is a farhelm marker.
///
/// `None` for a structurally unusable buffer (too short to hold `argc`, no
/// terminated exec path). Callers treat that exactly like an unreadable
/// environment.
///
/// Compiled on every platform, not just macOS, so its tests run in ordinary
/// CI on Linux: this is pure byte parsing with no syscall behind it, and it
/// is the part of the macOS path most worth pinning. The `test` arm of the
/// cfg is what keeps it from being dead code in a non-mac release build.
#[cfg(any(target_os = "macos", test))]
fn parse_procargs2(buf: &[u8]) -> Option<Vec<u8>> {
    let argc_bytes: [u8; 4] = buf.get(..4)?.try_into().ok()?;
    let argc = i32::from_ne_bytes(argc_bytes).max(0) as usize;

    // The exec path, then whatever alignment padding follows it. The
    // padding skip is unconditional rather than bounded by a count: only
    // one such run exists in the buffer (right here, before argv[0]), and
    // an empty argv[0] — the one thing this could swallow by mistake — is
    // not a shape any exec in this tree produces.
    let mut rest = buf.get(4..)?;
    let path_end = rest.iter().position(|&b| b == 0)?;
    rest = &rest[path_end + 1..];
    let argv_start = rest.iter().position(|&b| b != 0).unwrap_or(rest.len());
    rest = &rest[argv_start..];

    // Step over exactly argc NUL-terminated strings. Running out of buffer
    // mid-argv means there is no environment region at all, which is an
    // empty environment rather than a parse failure.
    for _ in 0..argc {
        match rest.iter().position(|&b| b == 0) {
            Some(end) => rest = &rest[end + 1..],
            None => return Some(Vec::new()),
        }
    }

    let mut environ = Vec::new();
    while let Some(end) = rest.iter().position(|&b| b == 0) {
        if end == 0 {
            // An empty entry terminates the environment region.
            break;
        }
        environ.extend_from_slice(&rest[..end]);
        environ.push(0);
        rest = &rest[end + 1..];
    }
    Some(environ)
}

/// Extract the argv region of a macOS `KERN_PROCARGS2` buffer: exactly
/// `argc` NUL-terminated strings after the exec path and its alignment
/// padding.
///
/// The header skip mirrors [`parse_procargs2`] — same buffer, same
/// layout, only a different region — but the failure direction is the
/// opposite: running out of buffer mid-argv is `None`, never an empty
/// argv. An empty argv would be a prefix a later proof could mistake for
/// the whole command line ("the process was invoked bare"), while the
/// truth is that the observation was cut short; refusing the evidence
/// keeps a truncated read from becoming a false entry-point match. The
/// byte total is capped at [`MAX_ARGV_BYTES_PER_PROCESS`] independently of
/// the fetch buffer: the kernel's answer also contains the executable path
/// and environment, which must not consume the argv evidence budget.
///
/// Like its sibling, the `test` arm of the cfg keeps it (and its tests)
/// alive in ordinary Linux CI.
#[cfg(any(target_os = "macos", test))]
fn parse_procargs2_argv(buf: &[u8]) -> Option<Vec<Vec<u8>>> {
    let argc_bytes: [u8; 4] = buf.get(..4)?.try_into().ok()?;
    let argc = i32::from_ne_bytes(argc_bytes).max(0) as usize;
    // A garbage argc must not size the collection: the loop below would
    // stop at the buffer end anyway, but the capacity reservation happens
    // first.
    if argc > 4096 {
        return None;
    }

    let mut rest = buf.get(4..)?;
    let path_end = rest.iter().position(|&b| b == 0)?;
    rest = &rest[path_end + 1..];
    let argv_start = rest.iter().position(|&b| b != 0).unwrap_or(rest.len());
    rest = &rest[argv_start..];

    let mut argv = Vec::with_capacity(argc.min(64));
    let mut total = 0usize;
    for _ in 0..argc {
        let end = rest.iter().position(|&b| b == 0)?;
        total += end;
        if total > MAX_ARGV_BYTES_PER_PROCESS {
            return None;
        }
        argv.push(rest[..end].to_vec());
        rest = &rest[end + 1..];
    }
    Some(argv)
}

/// Linux: the process table is `/proc`.
///
/// This is the original M2 implementation, moved here unchanged rather
/// than rewritten — including the `hidepid` handling and the last-`)`
/// `comm` parsing, both of which exist because of specific things real
/// hosts do.
#[cfg(not(target_os = "macos"))]
mod imp {
    use super::{ProcessListing, ProcessState};

    /// Whether an I/O error reading some `/proc/<pid>/...` path means the
    /// process (or its row) is simply gone, as opposed to a genuine problem
    /// this sweep must report. `ENOENT` is the ordinary shape (the path
    /// itself vanished), but `ESRCH` comes through this path too: opening a
    /// still-listed `/proc/<pid>/stat` whose process dies mid-read fails
    /// with ESRCH rather than ENOENT (observed on CI — the confirmation poll
    /// raced a SIGKILL'd pid's teardown and reported a false sweep failure),
    /// so both mean the same thing here: nothing left to worry about.
    fn is_gone_errno(e: &std::io::Error) -> bool {
        e.kind() == std::io::ErrorKind::NotFound || e.raw_os_error() == Some(libc::ESRCH)
    }

    /// Read one stat field by its position AFTER the `comm` field (index 0 is
    /// `state`, the third stat field overall). `rest` is everything following
    /// the LAST `)` in a `/proc/<pid>/stat` line — see [`parse_stat`] for why
    /// that boundary is found on raw bytes before this ever touches `&str`.
    fn stat_field(rest: &str, index: usize) -> Option<&str> {
        rest.split_whitespace().nth(index)
    }

    /// Parse a `/proc/<pid>/stat` line's state, parent pid, and kernel
    /// start-time (state is field 3 overall, the first token after `comm`;
    /// start-time is field 22, the 20th token after `comm`) from raw bytes.
    ///
    /// Bytes in, not `&str`, and the `comm` field's own bytes are never
    /// decoded at all: `comm` (the process name in parentheses) is whatever
    /// bytes the process named itself with via `PR_SET_NAME`/`argv[0]` and can
    /// contain arbitrary, non-UTF-8 data, spaces, or even parentheses — so
    /// this locates the LAST `)` as a raw byte search (valid regardless of
    /// what came before it) and only decodes the fixed-format, always-ASCII
    /// fields after it. A `comm` with a non-UTF-8 byte would otherwise fail
    /// the whole read, silently misreporting a live process as "gone" to
    /// [`super::listing`]'s caller — exactly the kind of
    /// resource-exhaustion-disguised-as-success bug the sweep works hard
    /// elsewhere to avoid.
    ///
    /// State is what lets the sweep's confirmation step recognize a zombie —
    /// a process that has already exited but has no ancestor left to reap it
    /// — as gone rather than as a stuck SIGKILL. Start-time is what makes a
    /// discovered pid safe to act on LATER, after other work (a signal, a
    /// sleep, another `/proc` walk) has given the kernel a chance to reuse
    /// it: `sweep::signal_validated` re-reads this same field immediately
    /// before signaling and refuses to act unless it still matches, which is
    /// the only way a numeric pid recorded minutes, seconds, or even
    /// microseconds ago can still be trusted.
    fn parse_stat(bytes: &[u8]) -> Result<(u32, u64, char), String> {
        let rest = fields_after_comm(bytes)?;
        let state = stat_field(rest, 0)
            .ok_or("stat content is missing the state field")?
            .chars()
            .next()
            .ok_or("stat content has an empty state field")?;
        let ppid = stat_field(rest, 1)
            .ok_or("stat content is missing the ppid field")?
            .parse::<u32>()
            .map_err(|e| format!("stat ppid field is unparseable: {e}"))?;
        let starttime = stat_field(rest, 19)
            .ok_or("stat content is missing the starttime field")?
            .parse::<u64>()
            .map_err(|e| format!("stat starttime field is unparseable: {e}"))?;
        Ok((ppid, starttime, state))
    }

    /// Everything after the LAST `)` of a `/proc/<pid>/stat` line, decoded:
    /// the fixed-format fields [`parse_stat`] explains the boundary of.
    fn fields_after_comm(bytes: &[u8]) -> Result<&str, String> {
        let Some(after_comm) = bytes.iter().rposition(|&b| b == b')') else {
            return Err(format!(
                "stat content has no ')' delimiting comm: {bytes:?}"
            ));
        };
        std::str::from_utf8(&bytes[after_comm + 1..])
            .map_err(|e| format!("stat fields after comm are not valid UTF-8: {e}"))
    }

    /// A `/proc/<pid>/stat` line's `num_threads` (field 20 overall, the
    /// 18th token after `comm`), for [`finished_exiting`].
    fn parse_num_threads(bytes: &[u8]) -> Result<u64, String> {
        stat_field(fields_after_comm(bytes)?, 17)
            .ok_or("stat content is missing the num_threads field")?
            .parse::<u64>()
            .map_err(|e| format!("stat num_threads field is unparseable: {e}"))
    }

    /// This process's own effective uid, for [`is_own_pid_dir`].
    fn euid() -> u32 {
        // SAFETY: geteuid takes no arguments and cannot fail.
        unsafe { libc::geteuid() }
    }

    /// Whether `/proc/<pid>` is owned by this process's own effective uid.
    ///
    /// Exists for hosts whose `/proc` is mounted `hidepid=1` (or stricter): a
    /// legitimate, common hardening option under which OTHER users' pid
    /// directories stay visible to `readdir` — so the walk below still
    /// enumerates them — but their contents (`stat`, `environ`, ...)
    /// become `EACCES`. That is routine and expected, not a sweep failure,
    /// so the host-wide listing asks this about every row: which are other
    /// users', and whether one it could not read is worth reporting. The
    /// single-pid reader calls it only AFTER a row read fails: a readable row
    /// still carries the start-time identity that callers should compare,
    /// while a foreign replacement hidden by `hidepid` is an ordinary miss
    /// rather than a teardown error. A pid that has already exited (or
    /// otherwise can't be stat'd at the directory level) is not this check's
    /// business to adjudicate — [`read_stat`]'s own `ENOENT` handling covers
    /// that — so failure to read the directory's metadata defaults to "ours",
    /// leaving the decision to the caller's normal fail-closed path.
    fn is_own_pid_dir(pid: u32) -> bool {
        use std::os::unix::fs::MetadataExt;
        match std::fs::metadata(format!("/proc/{pid}")) {
            Ok(metadata) => metadata.uid() == euid(),
            Err(_) => true,
        }
    }

    /// Read and parse `/proc/<pid>/stat`, keeping the raw state character
    /// so [`listing`] can ignore it and [`read_process`] can classify it.
    ///
    /// `Ok(None)` means the process is simply gone (`ENOENT`/`ESRCH`).
    /// Anything else that goes wrong — a permission error, a malformed or
    /// unrecognized stat format — comes back as `Err`. A caller may suppress
    /// that failure only after [`is_own_pid_dir`] proves the pid now belongs
    /// to another user; otherwise treating it as absence would let the sweep
    /// silently under-collect a live descendant and report itself clean when
    /// it was not.
    fn read_stat(pid: u32) -> Result<Option<(u32, u64, char)>, String> {
        match std::fs::read(format!("/proc/{pid}/stat")) {
            Ok(bytes) => parse_stat(&bytes).map(Some),
            Err(e) if is_gone_errno(&e) => Ok(None),
            Err(e) => Err(format!("reading /proc/{pid}/stat: {e}")),
        }
    }

    /// See [`super::listing`]. `readdir` over `/proc`, one numeric entry at
    /// a time.
    pub(super) fn listing() -> Result<ProcessListing, String> {
        let mut listing = ProcessListing::default();
        let entries = std::fs::read_dir("/proc").map_err(|e| format!("reading /proc: {e}"))?;
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(e) => {
                    listing.soft_errors.push(format!("iterating /proc: {e}"));
                    continue;
                }
            };
            let Some(pid) = entry
                .file_name()
                .to_str()
                .and_then(|s| s.parse::<u32>().ok())
            else {
                continue;
            };
            add_row(&mut listing, pid, is_own_pid_dir(pid), read_stat(pid));
        }
        Ok(listing)
    }

    /// File one process's row in `listing`, given whether it is this user's.
    ///
    /// A row of another user that cannot be read is dropped without an
    /// error: on a `hidepid=1` host that is every one of them. Pure over its
    /// inputs, since a test cannot make another user's process.
    fn add_row(
        listing: &mut ProcessListing,
        pid: u32,
        own: bool,
        row: Result<Option<(u32, u64, char)>, String>,
    ) {
        match row {
            Ok(Some((ppid, starttime, _state))) => {
                listing.table.insert(pid, (ppid, starttime));
                if !own {
                    listing.others.insert(pid);
                }
            }
            Ok(None) => {}
            Err(why) if own => listing.soft_errors.push(why),
            Err(_) => {}
        }
    }

    /// See [`super::read_process`]. When a row read fails, re-check its uid to
    /// distinguish a genuine failure for an owned process from a pid that the
    /// kernel recycled for another user. The latter is unreadable on a
    /// `hidepid=1` procfs mount, but it is no longer a process this sweep is
    /// responsible for reporting or signaling. Successful reads retain their
    /// full identity for the caller's start-time comparison, even if the
    /// process changed credentials after the earlier snapshot.
    ///
    /// `Z` is the kernel's zombie state letter; every other state means the
    /// process can still run.
    pub(super) fn read_process(pid: u32) -> Result<Option<(u32, u64, ProcessState)>, String> {
        let stat = match read_stat(pid) {
            Ok(stat) => stat,
            Err(_) if !is_own_pid_dir(pid) => return Ok(None),
            Err(error) => return Err(error),
        };
        Ok(stat.map(|(ppid, starttime, state)| {
            let state = if state == 'Z' {
                ProcessState::Zombie
            } else {
                ProcessState::Running
            };
            (ppid, starttime, state)
        }))
    }

    /// See [`super::finished_exiting`].
    ///
    /// One read of `/proc/<pid>/stat` answers it: the start identity, the
    /// state and the thread count (`num_threads`, the kernel's count of the
    /// group's threads) come from one consistent view. A thread leaves that
    /// count only when it is released, after it has closed its share of the
    /// descriptor table, while the leader stays counted until it is reaped,
    /// so a zombie leader with a count of one (or a leader being reaped,
    /// which reads as 0) is a process whose every thread has finished. Walking `/proc/<pid>/task` instead is not a
    /// snapshot: the kernel lists threads by position and resumes a listing
    /// that spans several reads at the position it had reached, so threads
    /// released meanwhile shift the rest and a live one can be skipped,
    /// which is exactly the moment this is asked about.
    ///
    /// A pid that is gone, or that now names another process (another start
    /// identity, or another user's process hidden as [`read_process`]
    /// describes), has finished exiting as far as the recorded one goes.
    pub(super) fn finished_exiting(pid: u32, start: u64) -> Result<bool, String> {
        let bytes = match std::fs::read(format!("/proc/{pid}/stat")) {
            Ok(bytes) => bytes,
            Err(e) if is_gone_errno(&e) => return Ok(true),
            Err(_) if !is_own_pid_dir(pid) => return Ok(true),
            Err(e) => return Err(format!("reading /proc/{pid}/stat: {e}")),
        };
        let (_, found, state) = parse_stat(&bytes)?;
        if found != start {
            return Ok(true);
        }
        // At most one, not exactly one: a leader caught while it is being
        // reaped reads as dead with a count of 0, and has long finished.
        Ok(matches!(state, 'Z' | 'X') && parse_num_threads(&bytes)? <= 1)
    }

    /// See [`super::read_environ`]. `/proc/<pid>/environ` is already
    /// exactly the NUL-delimited block the contract describes, so there is
    /// nothing to parse: every failure (gone, foreign uid, non-dumpable)
    /// collapses to `None`.
    pub(super) fn read_environ(pid: u32) -> Option<Vec<u8>> {
        std::fs::read(format!("/proc/{pid}/environ")).ok()
    }

    /// The raw bytes of `/proc/<pid>/exe`: the same source the emitter
    /// check has always read, exposed so the shared walk can capture the
    /// image once per edge instead of every consumer re-reading it.
    /// Failures (gone, foreign uid, non-dumpable) end collection at that
    /// process, which refuses the report when the terminal root lies above it.
    pub(super) fn process_exe(pid: u32) -> Result<Vec<u8>, String> {
        use std::os::unix::ffi::OsStrExt;
        std::fs::read_link(format!("/proc/{pid}/exe"))
            .map(|path| path.as_os_str().as_bytes().to_vec())
            .map_err(|error| format!("reading process {pid} executable: {error}"))
    }

    /// The process's current working directory, for resolving an entry
    /// point the process was handed as a relative spelling. `None` on any
    /// failure: the caller treats it as missing evidence.
    pub(super) fn process_cwd(pid: u32) -> Option<Vec<u8>> {
        use std::os::unix::ffi::OsStrExt;
        std::fs::read_link(format!("/proc/{pid}/cwd"))
            .ok()
            .map(|path| path.as_os_str().as_bytes().to_vec())
    }

    /// The process's command line from `/proc/<pid>/cmdline`, as
    /// [`argv_from_cmdline`] reads it. An unreadable one is `None` as well —
    /// missing evidence, not a walk failure.
    pub(super) fn read_process_argv(pid: u32) -> Option<Vec<Vec<u8>>> {
        argv_from_cmdline(std::fs::File::open(format!("/proc/{pid}/cmdline")).ok()?)
    }

    /// The bounded read and split of a `cmdline` file: NUL-separated argv
    /// with the trailing NUL the kernel always writes consumed. `None` when
    /// it is over [`super::MAX_ARGV_BYTES_PER_PROCESS`] or cut off (no
    /// terminating NUL): a readable prefix is never passed off as the whole
    /// command line (R-3M9FH). The read asks for one byte past the budget,
    /// because a prefix of exactly the budget can end in a NUL and look
    /// complete. Takes any reader so that tests can give it exact bytes.
    fn argv_from_cmdline(cmdline: impl std::io::Read) -> Option<Vec<Vec<u8>>> {
        use std::io::Read as _;
        let mut buf = Vec::new();
        cmdline
            .take((super::MAX_ARGV_BYTES_PER_PROCESS + 1) as u64)
            .read_to_end(&mut buf)
            .ok()?;
        if buf.len() > super::MAX_ARGV_BYTES_PER_PROCESS || !buf.ends_with(b"\0") {
            return None;
        }
        buf.pop();
        if buf.is_empty() {
            return Some(Vec::new());
        }
        Some(
            buf.split(|byte| *byte == 0)
                .map(|arg| arg.to_vec())
                .collect(),
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::collections::{HashMap, HashSet};

        /// A command line over the per-process budget, or without its final
        /// NUL, is refused; one of exactly the budget is returned whole.
        ///
        /// Why: which agent a conversation report came from is decided from
        /// command lines, and a prefix taken for a whole one could match an
        /// agent that the full one doesn't name (R-3M9FH). The longer of the
        /// two over the budget has an argument that ends exactly at it, where
        /// a read of no more than the budget would look complete. The macOS
        /// parser's refusals have a test of their own.
        #[farhelm_testtrace::test]
        fn cmdline_bytes_over_budget_or_unterminated_are_refused() {
            let sized = |bytes: usize| {
                let mut buf = b"agent\0".to_vec();
                buf.resize(bytes - 1, b'x');
                buf.push(0);
                buf
            };
            let limit = super::super::MAX_ARGV_BYTES_PER_PROCESS;
            let argv = argv_from_cmdline(&*sized(limit)).expect("exactly the budget");
            assert_eq!(argv, [b"agent".to_vec(), vec![b'x'; limit - 7]]);
            assert_eq!(argv_from_cmdline(&*sized(limit + 1)), None, "over budget");
            let longer = [sized(limit), b"more\0".to_vec()].concat();
            assert_eq!(argv_from_cmdline(&*longer), None, "an argument past it");
            assert_eq!(argv_from_cmdline(&b"agent\0--fl"[..]), None, "cut off");
        }

        /// `parse_stat`'s whole reason to exist: a `comm` field containing
        /// spaces AND a stray closing paren must not fool the last-`)` search
        /// into stopping early. This pins the kernel's actual escape hatch —
        /// `comm` can contain anything, including `)`, so only the LAST `)`
        /// in the whole line is the real delimiter, no matter how many
        /// look-alikes precede it.
        #[farhelm_testtrace::test]
        fn parse_stat_handles_comm_with_parens_and_spaces() {
            // comm = "1 (weird) name)" — spaces, an internal paren pair, AND
            // a trailing stray ')' that is NOT the kernel's own delimiter.
            // Wrapped by the kernel in its own parens, the line's tail reads
            // "...name))" — two closing parens back to back — and only the
            // second is real.
            let line: &[u8] =
                b"123 (1 (weird) name)) S 456 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 789";
            let (ppid, starttime, state) =
                parse_stat(line).expect("well-formed synthetic stat line");
            assert_eq!(ppid, 456, "ppid must be read from AFTER the true delimiter");
            assert_eq!(starttime, 789, "starttime is the 20th field after comm");
            assert_eq!(state, 'S', "state is the first field after comm");
        }

        /// `num_threads` is read from the same boundary as the other fields,
        /// at its own position (field 20 overall), not from a neighbour.
        ///
        /// Why: `finished_exiting` decides from it whether a zombie leader
        /// still has threads holding its descriptors, and its neighbours
        /// (`nice` and `itrealvalue`) are usually 0, so an off-by-one read
        /// would make every exiting process look finished.
        #[farhelm_testtrace::test]
        fn parse_num_threads_reads_field_twenty_after_a_tricky_comm() {
            let line: &[u8] =
                b"123 (1 (weird) name)) Z 456 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 7 0 789";
            assert_eq!(parse_num_threads(line), Ok(7));
            assert!(parse_num_threads(b"123 (short) Z 456").is_err());
        }

        /// `comm` is whatever bytes the process named itself with — it can be
        /// genuinely non-UTF-8 — and `parse_stat` must not choke on that, since
        /// only the LAST `)` is located via a raw byte search and everything
        /// before it (the non-UTF-8 comm included) is never decoded at all.
        /// Failing this would misreport a live, oddly-named process as
        /// unparseable, folding it into a reported sweep error over nothing
        /// more than a name it never chose to be `/proc`-friendly about.
        #[farhelm_testtrace::test]
        fn parse_stat_survives_non_utf8_bytes_in_comm() {
            let mut line = b"123 (bad".to_vec();
            line.push(0xff); // not valid UTF-8 on its own or in context here
            line.extend_from_slice(b"name) Z 456 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 789");
            let (ppid, starttime, state) =
                parse_stat(&line).expect("a non-UTF-8 comm must not fail parsing");
            assert_eq!(ppid, 456);
            assert_eq!(starttime, 789);
            assert_eq!(state, 'Z');
        }

        /// A stat line with no `)` at all (never happens for a real kernel-
        /// written row, but a corrupted read or a hostile fixture could
        /// produce one) must be a reported parse error, not a silent "gone" —
        /// conflating "malformed" with "absent" would let a genuinely live,
        /// misread process vanish from a sweep without a trace.
        #[farhelm_testtrace::test]
        fn parse_stat_rejects_a_line_with_no_delimiter() {
            assert!(parse_stat(b"garbage with no parens at all").is_err());
        }

        /// Specified: a readable row of another user is listed and named as
        /// one; an unreadable one is left out without an error; an
        /// unreadable row of this user is reported.
        ///
        /// Why: the first two are what lets a sweep see `sudo` at all
        /// without failing on a host that hides other users' processes, and
        /// the third is the sweep's rule that a process it should have been
        /// able to read never disappears silently.
        #[farhelm_testtrace::test]
        fn a_listing_keeps_other_users_rows_and_excuses_the_unreadable_ones() {
            let mut listing = ProcessListing::default();
            add_row(&mut listing, 10, true, Ok(Some((1, 100, 'S'))));
            add_row(&mut listing, 20, false, Ok(Some((10, 200, 'S'))));
            add_row(
                &mut listing,
                30,
                false,
                Err("permission denied".to_string()),
            );
            add_row(&mut listing, 40, true, Err("malformed".to_string()));
            add_row(&mut listing, 50, true, Ok(None));

            assert_eq!(
                listing.table,
                HashMap::from([(10, (1, 100)), (20, (10, 200))])
            );
            assert_eq!(listing.others, HashSet::from([20]));
            assert_eq!(listing.soft_errors, ["malformed"]);
        }

        /// The zombie mapping is the one state distinction the sweep's
        /// confirmation step depends on, and it is asserted here against a
        /// REAL process rather than a fixture because the mapping is only
        /// meaningful if the live read produces it: this process is its own
        /// witness, and it is certainly not a zombie.
        #[farhelm_testtrace::test]
        fn a_live_process_reads_back_as_running() {
            let me = std::process::id();
            let (_, _, state) = read_process(me)
                .expect("reading this process's own stat must not error")
                .expect("this process certainly exists");
            assert_eq!(state, ProcessState::Running);
        }
    }
}

/// macOS: the process table is `sysctl`, since there is no `/proc`.
///
/// Two `sysctl` trees carry everything the sweep needs. `kern.proc`
/// (`KERN_PROC_ALL` / `KERN_PROC_PID`) yields `struct kinfo_proc` rows with
/// parent pid, effective uid, start time, and process state; `kern.procargs2`
/// yields one process's exec-time argv and environment. The rows of other
/// users' processes are readable too, and name their owner, which is how
/// [`super::listing`] tells them apart; their argv and environment are not.
///
/// # Why the layout is spelled out here
///
/// The `libc` crate defines `kinfo_proc` for the BSDs but not for Apple, so
/// the layout below is transcribed from `<sys/sysctl.h>` (`kinfo_proc`,
/// `eproc`, `_pcred`, `_ucred`) and `<sys/proc.h>` (`extern_proc`) — a
/// frozen, decades-old ABI that `ps` and every process lister on the
/// platform already depend on. Only four fields are ever read; every other
/// field exists solely to place those four at the right offsets, which is
/// why the whole thing is `#[allow(dead_code)]`. Because a silent layout
/// mistake here would misread parent pids and uids rather than fail loudly,
/// the size and all four read offsets are asserted at COMPILE time against
/// the values Apple's headers produce.
#[cfg(target_os = "macos")]
mod imp {
    use super::{ProcessListing, ProcessState};
    use std::ffi::{c_char, c_int, c_short, c_uchar, c_uint, c_ushort, c_void};
    use std::mem::{offset_of, size_of};

    /// `struct extern_proc` from `<sys/proc.h>`: the "process" half of a
    /// `kinfo_proc` row. Only `p_starttime` and `p_stat` are read.
    ///
    /// The leading field is a union in C (`p_un`, holding either a
    /// run-queue pointer pair or the start time); both arms are 16 bytes,
    /// and only the start-time arm is meaningful in a `kinfo_proc` handed
    /// out by `sysctl`, so it is spelled as the `timeval` directly.
    #[repr(C)]
    #[allow(dead_code, non_snake_case)]
    struct ExternProc {
        p_starttime: libc::timeval,
        p_vmspace: *mut c_void,
        p_sigacts: *mut c_void,
        p_flag: c_int,
        p_stat: c_char,
        p_pid: libc::pid_t,
        p_oppid: libc::pid_t,
        p_dupfd: c_int,
        user_stack: *mut c_char,
        exit_thread: *mut c_void,
        p_debugger: c_int,
        sigwait: c_int,
        p_estcpu: c_uint,
        p_cpticks: c_int,
        p_pctcpu: u32,
        p_wchan: *mut c_void,
        p_wmesg: *mut c_char,
        p_swtime: c_uint,
        p_slptime: c_uint,
        p_realtimer: libc::itimerval,
        p_rtime: libc::timeval,
        p_uticks: u64,
        p_sticks: u64,
        p_iticks: u64,
        p_traceflag: c_int,
        p_tracep: *mut c_void,
        p_siglist: c_int,
        p_textvp: *mut c_void,
        p_holdcnt: c_int,
        p_sigmask: u32,
        p_sigignore: u32,
        p_sigcatch: u32,
        p_priority: c_uchar,
        p_usrpri: c_uchar,
        p_nice: c_char,
        p_comm: [c_char; 17],
        p_pgrp: *mut c_void,
        p_addr: *mut c_void,
        p_xstat: c_ushort,
        p_acflag: c_ushort,
        p_ru: *mut c_void,
    }

    /// `struct _pcred` from `<sys/sysctl.h>`. Never read; present to place
    /// the `_ucred` that follows it.
    #[repr(C)]
    #[allow(dead_code)]
    struct PCred {
        pc_lock: [c_char; 72],
        pc_ucred: *mut c_void,
        p_ruid: libc::uid_t,
        p_svuid: libc::uid_t,
        p_rgid: libc::gid_t,
        p_svgid: libc::gid_t,
        p_refcnt: c_int,
    }

    /// `struct _ucred` from `<sys/sysctl.h>`. `cr_uid` is the effective uid
    /// that tells this user's processes from others'.
    #[repr(C)]
    #[allow(dead_code)]
    struct UCred {
        cr_ref: i32,
        cr_uid: libc::uid_t,
        cr_ngroups: c_short,
        cr_groups: [libc::gid_t; 16],
    }

    /// `struct vmspace` from `<sys/vm.h>`, in the shape `eproc` embeds it.
    /// Never read; present for its 64 bytes of offset.
    #[repr(C)]
    #[allow(dead_code)]
    struct VmSpace {
        vm_refcnt: c_int,
        vm_shm: *mut c_char,
        vm_rssize: i32,
        vm_swrss: i32,
        vm_tsize: i32,
        vm_dsize: i32,
        vm_ssize: i32,
        vm_taddr: *mut c_char,
        vm_daddr: *mut c_char,
        vm_maxsaddr: *mut c_char,
    }

    /// `struct eproc` from `<sys/sysctl.h>`: the "external" half of a
    /// `kinfo_proc` row. Only `e_ucred.cr_uid` and `e_ppid` are read.
    #[repr(C)]
    #[allow(dead_code)]
    struct EProc {
        e_paddr: *mut c_void,
        e_sess: *mut c_void,
        e_pcred: PCred,
        e_ucred: UCred,
        e_vm: VmSpace,
        e_ppid: libc::pid_t,
        e_pgid: libc::pid_t,
        e_jobc: c_short,
        e_tdev: i32,
        e_tpgid: libc::pid_t,
        e_tsess: *mut c_void,
        e_wmesg: [c_char; 8],
        e_xsize: i32,
        e_xrssize: c_short,
        e_xccount: c_short,
        e_xswrss: c_short,
        e_flag: i32,
        e_login: [c_char; 12],
        e_spare: [i32; 4],
    }

    /// `struct kinfo_proc` from `<sys/sysctl.h>` — one row of the
    /// `kern.proc` sysctl's answer.
    #[repr(C)]
    struct KinfoProc {
        kp_proc: ExternProc,
        kp_eproc: EProc,
    }

    /// The layout guard. These are the values Apple's own headers produce
    /// on 64-bit Darwin (verified by compiling `offsetof` assertions against
    /// them); a transcription slip anywhere above would move one of them and
    /// break the build, which is enormously preferable to reading a parent
    /// pid out of the middle of some other field at runtime and quietly
    /// sweeping the wrong tree.
    const _: () = {
        assert!(size_of::<KinfoProc>() == 648);
        assert!(offset_of!(KinfoProc, kp_proc.p_starttime) == 0);
        assert!(offset_of!(KinfoProc, kp_proc.p_stat) == 36);
        assert!(offset_of!(KinfoProc, kp_eproc.e_ucred.cr_uid) == 420);
        assert!(offset_of!(KinfoProc, kp_eproc.e_ppid) == 560);
    };

    /// How many times the `KERN_PROC_ALL` fetch re-asks for a size after
    /// the table grew between the sizing call and the fetch.
    ///
    /// The race is inherent to the two-call `sysctl` idiom (ask how big,
    /// then read) and is ordinary on a busy host, not pathological — each
    /// retry re-sizes against a fresher table, so convergence is the normal
    /// case and this bound is only a guard against livelock under a fork
    /// storm. Exhausting it is a hard [`listing`] error, never an empty
    /// map, per this module's fail-closed contract.
    const MAX_SIZE_RETRIES: usize = 5;

    /// Slack rows added on top of the size `sysctl` reported, so the common
    /// case of a handful of processes starting between the two calls costs
    /// nothing instead of a retry.
    const SIZE_HEADROOM_ROWS: usize = 32;

    /// This process's own effective uid, by which [`listing`] tells this
    /// user's processes from everybody else's.
    fn euid() -> libc::uid_t {
        // SAFETY: geteuid takes no arguments and cannot fail.
        unsafe { libc::geteuid() }
    }

    /// The start-time identity token for one row: the process's start
    /// `timeval` folded to whole microseconds.
    ///
    /// Injective and stable over a process's life, which is all the sweep's
    /// pid-reuse check needs — and it must be computed here and ONLY here,
    /// because [`listing`] and [`read_process`] compare their results
    /// against each other. Clamping the components at zero rather than
    /// casting blindly keeps a nonsensical negative from the kernel (which
    /// should never happen) from wrapping into a value that could collide
    /// with a real one.
    fn starttime_key(start: &libc::timeval) -> u64 {
        let secs = start.tv_sec.max(0) as u64;
        let usecs = start.tv_usec.max(0) as u64;
        secs.saturating_mul(1_000_000).saturating_add(usecs)
    }

    /// Classify one row's `p_stat`. `SZOMB` (from `<sys/proc.h>`) is the
    /// value a process wears once it has exited and is waiting to be
    /// reaped; every other value — running, sleeping, stopped, idle —
    /// means it can still execute code, which is the only distinction the
    /// sweep draws.
    fn state_of(row: &KinfoProc) -> ProcessState {
        if row.kp_proc.p_stat as u32 == libc::SZOMB {
            ProcessState::Zombie
        } else {
            ProcessState::Running
        }
    }

    /// Fetch `kern.proc` rows for one selector (`KERN_PROC_ALL` with `arg`
    /// 0, or `KERN_PROC_PID` with a pid).
    ///
    /// Sizes with a `NULL` probe, allocates with headroom, and retries on
    /// `ENOMEM` — the classic Darwin process-table race, where the answer
    /// outgrows the buffer between the two calls. An empty result is a
    /// legitimate answer (`KERN_PROC_PID` for a pid that no longer exists),
    /// not an error.
    fn kern_proc(selector: c_int, arg: c_int) -> std::io::Result<Vec<KinfoProc>> {
        let mut mib: [c_int; 4] = [libc::CTL_KERN, libc::KERN_PROC, selector, arg];
        for _ in 0..MAX_SIZE_RETRIES {
            let mut needed: libc::size_t = 0;
            // SAFETY: `mib` is a live array of exactly the 4 elements
            // declared to sysctl; a NULL `oldp` with a non-NULL `oldlenp`
            // is the documented "how big is the answer" form and writes
            // only through `needed`.
            let sized = unsafe {
                libc::sysctl(
                    mib.as_mut_ptr(),
                    4,
                    std::ptr::null_mut(),
                    &mut needed,
                    std::ptr::null_mut(),
                    0,
                )
            };
            if sized != 0 {
                return Err(std::io::Error::last_os_error());
            }
            if needed == 0 {
                return Ok(Vec::new());
            }

            let rows = needed.div_ceil(size_of::<KinfoProc>()) + SIZE_HEADROOM_ROWS;
            let mut buf: Vec<KinfoProc> = Vec::with_capacity(rows);
            let mut len = rows * size_of::<KinfoProc>();
            // SAFETY: `buf` has capacity for `rows` rows and `len` is
            // exactly that many bytes, so sysctl writes only within the
            // allocation; it reports how much it actually wrote back
            // through `len`, and `set_len` below admits only whole rows the
            // kernel initialized. Every field of `KinfoProc` is a plain
            // integer, array, or raw pointer, so any initialized bit
            // pattern is a valid value.
            let fetched = unsafe {
                libc::sysctl(
                    mib.as_mut_ptr(),
                    4,
                    buf.as_mut_ptr().cast::<c_void>(),
                    &mut len,
                    std::ptr::null_mut(),
                    0,
                )
            };
            if fetched != 0 {
                let err = std::io::Error::last_os_error();
                if err.raw_os_error() == Some(libc::ENOMEM) {
                    // The table grew past even the headroom: re-size and
                    // try again rather than reporting a failure for what is
                    // just a busy host.
                    continue;
                }
                return Err(err);
            }
            // SAFETY: sysctl wrote `len` bytes into the allocation; whole
            // rows within that are initialized.
            unsafe { buf.set_len(len / size_of::<KinfoProc>()) };
            return Ok(buf);
        }
        Err(std::io::Error::other(format!(
            "the kern.proc table kept outgrowing its buffer across {MAX_SIZE_RETRIES} attempts"
        )))
    }

    /// See [`super::listing`]. One `KERN_PROC_ALL` sysctl.
    ///
    /// The soft-error list is always empty here and that is not an
    /// oversight: the whole table arrives in a single syscall, so there is
    /// no per-process read that could fail on its own. Either the table was
    /// read or it was not.
    ///
    /// pid 0 (the kernel task) is dropped: it is nobody's descendant, and
    /// no signal should ever be aimed at it.
    pub(super) fn listing() -> Result<ProcessListing, String> {
        let rows = kern_proc(libc::KERN_PROC_ALL, 0)
            .map_err(|e| format!("reading the kern.proc process table: {e}"))?;
        let me = euid();
        let mut listing = ProcessListing::default();
        for row in &rows {
            let pid = row.kp_proc.p_pid;
            if pid <= 0 {
                continue;
            }
            let pid = pid as u32;
            let ppid = row.kp_eproc.e_ppid.max(0) as u32;
            listing
                .table
                .insert(pid, (ppid, starttime_key(&row.kp_proc.p_starttime)));
            if row.kp_eproc.e_ucred.cr_uid != me {
                listing.others.insert(pid);
            }
        }
        Ok(listing)
    }

    /// See [`super::finished_exiting`]: on macOS a zombie has already
    /// closed its descriptors, so the process row alone answers.
    pub(super) fn finished_exiting(pid: u32, start: u64) -> Result<bool, String> {
        Ok(!matches!(
            read_process(pid)?,
            Some((_, found, ProcessState::Running)) if found == start
        ))
    }

    /// See [`super::read_process`]. One `KERN_PROC_PID` sysctl.
    ///
    /// An empty answer means the pid is gone, and so does `ESRCH`: Darwin
    /// has answered both ways for a vanished pid across releases, and the
    /// two mean the same thing to the sweep. No uid filter is needed here: a
    /// readable row for a foreign replacement still carries the start time
    /// callers compare against the recorded identity, while a sysctl failure
    /// remains an error rather than being mistaken for absence.
    pub(super) fn read_process(pid: u32) -> Result<Option<(u32, u64, ProcessState)>, String> {
        let rows = match kern_proc(libc::KERN_PROC_PID, pid as c_int) {
            Ok(rows) => rows,
            Err(e) if e.raw_os_error() == Some(libc::ESRCH) => return Ok(None),
            Err(e) => return Err(format!("reading kern.proc for pid {pid}: {e}")),
        };
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        Ok(Some((
            row.kp_eproc.e_ppid.max(0) as u32,
            starttime_key(&row.kp_proc.p_starttime),
            state_of(row),
        )))
    }

    /// The kernel's `kern.argmax`: the hard ceiling on one process's
    /// combined argv and environment, and therefore on any
    /// `KERN_PROCARGS2` answer.
    ///
    /// This sizes both [`read_environ`] and [`read_process_argv`], and
    /// that is a correctness requirement rather than a simplification: XNU
    /// has a long-standing `KERN_PROCARGS2` bug (observed on this
    /// project's own hardware, macOS 26.5.1) where the NULL-`oldp` size probe
    /// underestimates — it fails to count the 17-byte `executable_path=`
    /// prefix — and a fetch into a buffer of exactly the probed size does
    /// not fail: it SUCCEEDS and fills the buffer with zeros. A zero-fill
    /// parses as an empty environment, which silently disabled the entire
    /// marker half of the sweep. Apple's own `ps` has always sized this
    /// buffer from `kern.argmax` instead of probing, and crashpad and
    /// golang's x/sys carry explicit workarounds for the same bug:
    /// <https://groups.google.com/a/chromium.org/g/crashpad-dev/c/ASKdHGWG5bA>,
    /// <https://github.com/golang/go/issues/60047>. Since the args area
    /// can never exceed argmax by definition, an argmax-sized buffer can
    /// never be "too small" and the buggy path is unreachable.
    ///
    /// Cached because it is fixed for the life of the boot while
    /// process reads recur in sweep and ancestry observations. A failed
    /// read falls back to a generous fixed size rather than giving up —
    /// deliberately NOT the 4 KiB POSIX `ARG_MAX` floor, which on a host
    /// with a bigger real argmax would recreate the undersized-buffer
    /// zero-fill above. One megabyte is `kern.argmax`'s actual value on
    /// every macOS this project has met.
    fn arg_max() -> usize {
        static CACHED: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *CACHED.get_or_init(|| {
            let mut mib: [c_int; 2] = [libc::CTL_KERN, libc::KERN_ARGMAX];
            let mut value: c_int = 0;
            let mut len = size_of::<c_int>();
            // SAFETY: `mib` holds exactly the 2 elements declared, and the
            // out-buffer is one live `c_int` with `len` saying so.
            let ok = unsafe {
                libc::sysctl(
                    mib.as_mut_ptr(),
                    2,
                    (&raw mut value).cast::<c_void>(),
                    &mut len,
                    std::ptr::null_mut(),
                    0,
                )
            } == 0;
            if ok && value > 0 {
                value as usize
            } else {
                1024 * 1024
            }
        })
    }

    /// See [`super::read_environ`]. One `kern.procargs2` sysctl, parsed by
    /// [`super::parse_procargs2`] — which is where the argv region gets
    /// dropped, and where the reasoning for dropping it lives.
    ///
    /// Sized from [`arg_max`], never from the NULL-`oldp` probe. A probe
    /// looks like the ordinary idiom and is exactly wrong for THIS node:
    /// XNU's estimate comes back short, and a fetch into a buffer of the
    /// probed size succeeds while writing zeros — see [`arg_max`]'s docs
    /// for the bug's shape and references. The first cut here probed, and
    /// on real hardware every environment came back empty: the sweep's
    /// marker half was silently disabled while every test that does not
    /// spawn a real process still passed.
    ///
    /// Every failure collapses to `None`: Darwin answers `EINVAL` for a
    /// process this one does not own (there is no readable-but-empty case
    /// to distinguish), `ESRCH` for one that exited, and the caller treats
    /// all of it as "no marker" regardless.
    pub(super) fn read_environ(pid: u32) -> Option<Vec<u8>> {
        let mut mib: [c_int; 3] = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid as c_int];
        let needed = arg_max();
        let mut buf = vec![0u8; needed];
        let mut len = needed;
        // SAFETY: `buf` owns `needed` bytes and `len` says exactly that, so
        // sysctl writes only within the allocation; `len` comes back as the
        // number of bytes actually written, and the truncate below keeps
        // the parser away from anything the kernel did not fill in.
        let fetched = unsafe {
            libc::sysctl(
                mib.as_mut_ptr(),
                3,
                buf.as_mut_ptr().cast::<c_void>(),
                &mut len,
                std::ptr::null_mut(),
                0,
            )
        };
        if fetched != 0 {
            return None;
        }
        buf.truncate(len);
        super::parse_procargs2(&buf)
    }

    /// The raw bytes of `proc_pidpath`: the same source the emitter
    /// check has always read, exposed so the shared walk can capture the
    /// image once per edge instead of every consumer re-reading it.
    pub(super) fn process_exe(pid: u32) -> Result<Vec<u8>, String> {
        let pid = i32::try_from(pid).map_err(|_| "process PID is out of range".to_string())?;
        let mut path = [0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
        // SAFETY: the kernel receives the buffer's exact writable capacity.
        let len = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) };
        if len <= 0 {
            return Err(format!(
                "reading process {pid} executable: {}",
                std::io::Error::last_os_error()
            ));
        }
        let bytes = &path[..len as usize];
        Ok(bytes.strip_suffix(&[0]).unwrap_or(bytes).to_vec())
    }

    /// No working-directory read on macOS: OMP's relative entry resolution
    /// has never had one here (it read `/proc`), so a relative spelling
    /// stays unresolved exactly as before.
    pub(super) fn process_cwd(_pid: u32) -> Option<Vec<u8>> {
        None
    }

    /// The bounded argv region of a fresh `KERN_PROCARGS2` buffer: the
    /// same sysctl fetch the environ reader performs, parsed for argv
    /// instead of environ. Capped, truncated-safe, and `None` on every
    /// failure exactly like the environ reader's contract.
    pub(super) fn read_process_argv(pid: u32) -> Option<Vec<Vec<u8>>> {
        let pid = i32::try_from(pid).ok()?;
        let mut mib: [c_int; 3] = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid as c_int];
        // The kernel returns the executable path and environment too. Sizing
        // the whole response to the argv budget can lose short, valid argv
        // when the environment is large. A short buffer is not guaranteed
        // to fail: see arg_max's documented zero-fill observation.
        let needed = arg_max();
        let mut buf = vec![0u8; needed];
        let mut len = needed;
        // SAFETY: `buf` owns `needed` bytes and `len` says exactly that,
        // so sysctl writes only within the allocation; `len` comes back
        // as the number of bytes actually written, and the truncate below
        // keeps the parser away from anything the kernel did not fill in.
        let fetched = unsafe {
            libc::sysctl(
                mib.as_mut_ptr(),
                3,
                buf.as_mut_ptr().cast::<c_void>(),
                &mut len,
                std::ptr::null_mut(),
                0,
            )
        };
        if fetched != 0 {
            return None;
        }
        buf.truncate(len);
        // The parser keeps the argv evidence budget independent of the
        // full-response allocation and refuses a truncated argv region.
        super::parse_procargs2_argv(&buf)
    }
}

/// A marked, long-lived child process for kill-sweep and environ tests —
/// THIS test binary re-invoked in a sleeper mode, never a system binary.
///
/// Why the contortion instead of `sh -c "sleep 30"`: macOS 26+ withholds
/// the entire environment region of `KERN_PROCARGS2` when the target's
/// exec'd image is an Apple PLATFORM binary — observed on macOS 26.5.1,
/// where `/bin/sleep` and `sh` children answered argv-only (`len` covering
/// exactly argc + exec path + argv) while the same read of a locally
/// compiled child returned the full environment. A test child that the
/// marker scan cannot see does not exercise the marker mechanism; it
/// proves nothing and fails on every modern Mac. The one binary a test can
/// rely on being locally built — and therefore readable — is the test
/// executable itself, which libtest happily re-invokes as a single-test
/// child. (The withholding itself is pinned by its own test below, so if
/// Apple ever lifts it, the record gets corrected rather than silently
/// drifting.)
///
/// The child announces itself on stdout before sleeping and [`spawn`]
/// waits for that line. The handshake is load-bearing, not tidiness:
/// `spawn` returns once the child EXISTS, not once it has finished
/// `exec`ing, and a pre-exec child still shows its parent's environment —
/// under load that read raced and failed for reasons unrelated to what any
/// caller pins. It also confirms libtest really reached the sleeper test,
/// rather than exiting early over an argument-parsing change.
#[cfg(test)]
pub(crate) mod sleeper {
    /// Printed by the sleeper child once its own test body is running —
    /// i.e., strictly after `exec`, when its environment is its own.
    const READY_LINE: &str = "SLEEPER_READY";

    /// The env var that turns the sleeper test below into an actual
    /// sleeper. Set on the CHILD only (`Command::env`); the test process's
    /// own environment is never touched (a repo-wide rule).
    const SLEEPER_MODE_ENV: &str = "FARHELM_TEST_SLEEPER_MODE";

    /// Set on a sleeper CHILD (via `extra_env`) to make it ignore SIGTERM,
    /// the way an interactive shell does: the fixture for the sweep's
    /// hang-up of tab processes. Like [`SLEEPER_MODE_ENV`] it is only ever
    /// set on a child's command, never in the test process's environment.
    pub(crate) const SLEEPER_IGNORE_TERM_ENV: &str = "FARHELM_TEST_SLEEPER_IGNORE_TERM";

    /// Build the sleeper's command: the test binary re-invoked in sleeper
    /// mode, carrying exactly the farhelm markers `extra_env` declares and
    /// no others.
    ///
    /// The ambient-marker scrub is the load-bearing part. The test runner
    /// itself may be running inside a Farhelm session — the ordinary state
    /// of an agent developing farhelm on a farhelm-supervised box — where
    /// `FARHELM_AGENT_ID` (or, from a tab, `FARHELM_TAB_ID`) sits in the
    /// runner's own environment. A sleeper inheriting a marker its caller
    /// never declared is no longer the shape the caller meant to spawn:
    /// the sweep tests' marked process, declared with a session marker
    /// only, picked up the host session's agent marker and read to the
    /// sweep as another launch's agent — which the cross-session boundary
    /// correctly refuses, failing four sweep tests on such hosts while CI
    /// (marker-free) stayed green. Same bug class, and same child-only
    /// remedy, as `MarkedDecoy::command`'s scrub in the e2e harness.
    /// `env_remove` runs before `extra_env` is applied, so a test that
    /// WANTS a marker still gets it by declaring it.
    ///
    /// Split from [`spawn`] so a test can assert the CONFIGURED env ops
    /// via `Command::get_envs`: the scrub only changes a live child's
    /// environment on a host whose runner carries the markers, so
    /// inspecting the child would prove nothing on clean CI, while the
    /// builder's op list is the same everywhere.
    fn command(extra_env: &[(&str, &str)]) -> std::process::Command {
        let exe = std::env::current_exe().expect("the test binary knows its own path");
        let mut cmd = std::process::Command::new(exe);
        // `--exact` addresses the one test by its full libtest path;
        // `--nocapture` is what lets its READY line reach the pipe instead
        // of libtest's capture buffer.
        cmd.args([
            "--exact",
            "procs::sleeper::runs_as_a_sleeper_child_when_asked",
            "--nocapture",
        ]);
        cmd.env(SLEEPER_MODE_ENV, "1");
        cmd.env_remove(crate::launch::SESSION_ID_ENV_VAR);
        cmd.env_remove(crate::launch::AGENT_ID_ENV_VAR);
        cmd.env_remove(crate::launch::TAB_ID_ENV_VAR);
        for (key, value) in extra_env {
            cmd.env(key, value);
        }
        cmd
    }

    /// Spawn the sleeper with `extra_env` in its environment, returning
    /// once it is provably past `exec`. The caller owns `kill`/`wait`;
    /// clippy's zombie lint cannot see across that handoff, and the panic
    /// paths in here leak at most one 30-second sleeper.
    #[allow(clippy::zombie_processes)]
    pub(crate) fn spawn(extra_env: &[(&str, &str)]) -> std::process::Child {
        use std::io::BufRead as _;
        let mut child = command(extra_env)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("re-spawning the test binary as a sleeper");
        let stdout = child.stdout.take().expect("a piped stdout was requested");
        // libtest prints its own header lines first; scan until the
        // sleeper speaks. EOF before that means it never started sleeping
        // (typically a libtest CLI change) — fail here, loudly, rather
        // than let the caller's assertion fire for the wrong reason.
        let mut lines = std::io::BufReader::new(stdout).lines();
        loop {
            let line = lines
                .next()
                .expect("the sleeper child exited before announcing readiness")
                .expect("reading the sleeper child's stdout");
            if line.trim() == READY_LINE {
                return child;
            }
        }
    }

    /// The sleeper's builder must scrub every farhelm marker the runner
    /// could ambiently carry, and a declared marker must survive the
    /// scrub.
    ///
    /// This pins the fix for the four sweep tests that failed only when
    /// the suite ran inside a Farhelm session (see [`command`]'s docs for
    /// the mechanism). Asserted against `Command::get_envs` — the
    /// CONFIGURED operations — because a live child's environment only
    /// differs from a clean one on a polluted host, so this is the one
    /// observation that fails the same way everywhere, CI included.
    #[farhelm_testtrace::test]
    fn sleeper_command_scrubs_ambient_markers_but_keeps_declared_ones() {
        let cmd = command(&[(crate::launch::SESSION_ID_ENV_VAR, "declared-session")]);
        let configured: std::collections::HashMap<_, _> = cmd
            .get_envs()
            .map(|(key, value)| (key.to_os_string(), value.map(|v| v.to_os_string())))
            .collect();
        assert_eq!(
            configured
                .get(std::ffi::OsStr::new(crate::launch::SESSION_ID_ENV_VAR))
                .cloned(),
            Some(Some("declared-session".into())),
            "a marker the caller declares must survive the scrub"
        );
        for removed in [
            crate::launch::AGENT_ID_ENV_VAR,
            crate::launch::TAB_ID_ENV_VAR,
        ] {
            assert_eq!(
                configured.get(std::ffi::OsStr::new(removed)).cloned(),
                Some(None),
                "{removed} must be configured as removed, or a runner inside a farhelm \
                 session leaks it into every sleeper"
            );
        }
    }

    /// Not a test of anything: the body [`spawn`]'s children execute. In
    /// an ordinary suite run the mode env var is absent and this returns
    /// immediately as a trivially green test; as a spawned child it
    /// announces readiness and sleeps. The 30s bound is the leak ceiling
    /// if a caller panics before its sweep runs, same as the `sleep 30`
    /// it replaced. Keep this stand-in outside automatic trace capture: its
    /// expected termination belongs to the parent test, and cannot complete
    /// an independent capture session.
    #[test]
    fn runs_as_a_sleeper_child_when_asked() {
        if std::env::var_os(SLEEPER_MODE_ENV).is_none() {
            return;
        }
        use std::io::Write as _;
        if std::env::var_os(SLEEPER_IGNORE_TERM_ENV).is_some() {
            // Installed BEFORE the readiness line, so a parent that
            // signals the moment it reads READY can never catch the
            // default disposition instead of the ignoring one.
            //
            // SAFETY: `signal(2)` needs only a valid signal number and
            // disposition; `SIG_IGN` installs no handler code.
            unsafe {
                libc::signal(libc::SIGTERM, libc::SIG_IGN);
            }
        }
        println!("{READY_LINE}");
        std::io::stdout()
            .flush()
            .expect("flushing the readiness line");
        // sleep-ok: hold the announced fixture process alive for the parent's sweep, with a finite lifetime if its owner fails.
        std::thread::sleep(std::time::Duration::from_secs(30));
    }
}

#[cfg(test)]
mod tests {
    use super::omp::*;
    use super::*;

    /// Build a `KERN_PROCARGS2` buffer the way the Darwin kernel lays one
    /// out, so the parser is exercised against the real shape rather than
    /// against its own assumptions: `argc`, the exec path, alignment
    /// padding, argv, then the environment.
    fn procargs2(argv: &[&str], environ: &[&str], padding: usize) -> Vec<u8> {
        let mut buf = (argv.len() as i32).to_ne_bytes().to_vec();
        buf.extend_from_slice(b"/usr/bin/thing\0");
        buf.extend(std::iter::repeat_n(0u8, padding));
        for arg in argv {
            buf.extend_from_slice(arg.as_bytes());
            buf.push(0);
        }
        for entry in environ {
            buf.extend_from_slice(entry.as_bytes());
            buf.push(0);
        }
        buf
    }

    /// The parser's contract in one pass: the environment region comes back
    /// as a NUL-delimited block, and the exec path, the alignment padding,
    /// and every argv element are gone from it.
    ///
    /// Worth pinning as its own test because the argv skip is counted, not
    /// searched for: an off-by-one in the padding skip or the argc loop
    /// shifts the boundary and silently leaks command-line bytes into what
    /// the sweep treats as a process's environment.
    #[farhelm_testtrace::test]
    fn procargs2_parsing_yields_the_environment_region_alone() {
        let buf = procargs2(
            &["thing", "--flag", "value"],
            &["PATH=/bin", "FARHELM_SESSION_ID=abc-123"],
            7,
        );
        let environ = parse_procargs2(&buf).expect("a well-formed buffer must parse");
        assert_eq!(environ, b"PATH=/bin\0FARHELM_SESSION_ID=abc-123\0");
    }

    /// The reason argv is excluded at all: a process whose COMMAND LINE
    /// carries a session marker must not be claimed by that session's
    /// sweep.
    ///
    /// This is the platform-agreement claim, and it is a safety one. Linux
    /// reads `/proc/<pid>/environ`, which can never contain argv; macOS
    /// reads a buffer that holds both. If the argv region leaked through,
    /// `grep FARHELM_SESSION_ID=<id> logfile` — or an editor with such a
    /// file open — would be SIGKILLed by a stop it has nothing to do with,
    /// on macOS only.
    #[farhelm_testtrace::test]
    fn a_marker_on_the_command_line_never_reaches_the_environment_block() {
        let marker = "FARHELM_SESSION_ID=abc-123";
        let buf = procargs2(&["grep", marker, "app.log"], &["PATH=/bin"], 3);
        let environ = parse_procargs2(&buf).expect("a well-formed buffer must parse");
        assert_eq!(environ, b"PATH=/bin\0");
        assert!(
            !environ
                .windows(marker.len())
                .any(|w| w == marker.as_bytes()),
            "argv bytes must not appear anywhere in the environment block"
        );
    }

    /// An empty entry ends the environment region, and a truncated trailing
    /// entry is dropped rather than guessed at.
    ///
    /// Both matter for the same reason: the block this returns is fed
    /// straight to exact, whole-entry marker matching, so a half-read entry
    /// admitted as if it were complete could match a marker whose value was
    /// cut short — claiming a process for the wrong session.
    #[farhelm_testtrace::test]
    fn procargs2_parsing_stops_at_an_empty_entry_and_drops_a_truncated_tail() {
        let mut buf = procargs2(&["thing"], &["A=1"], 1);
        buf.push(0); // the empty entry that ends the region
        buf.extend_from_slice(b"B=2\0");
        assert_eq!(parse_procargs2(&buf).unwrap(), b"A=1\0");

        let mut truncated = procargs2(&["thing"], &["A=1"], 1);
        truncated.extend_from_slice(b"FARHELM_SESSION_ID=abc"); // no NUL
        assert_eq!(parse_procargs2(&truncated).unwrap(), b"A=1\0");
    }

    /// Structurally unusable buffers must answer `None` (which the caller
    /// reads as "no marker") rather than panicking or inventing an
    /// environment out of whatever bytes are present. A short read from a
    /// process exiting mid-sysctl is the realistic source.
    #[farhelm_testtrace::test]
    fn procargs2_parsing_rejects_buffers_it_cannot_trust() {
        assert!(parse_procargs2(b"").is_none());
        assert!(parse_procargs2(b"\x01\x00").is_none(), "argc is truncated");
        assert!(
            parse_procargs2(b"\x01\x00\x00\x00/usr/bin/thing").is_none(),
            "the exec path has no terminator, so nothing after it can be located"
        );
        // argc claims more argv entries than the buffer holds: an empty
        // environment, not a parse failure.
        let buf = procargs2(&["a"], &[], 1);
        let mut greedy = 9i32.to_ne_bytes().to_vec();
        greedy.extend_from_slice(&buf[4..]);
        assert_eq!(parse_procargs2(&greedy).unwrap(), b"");
    }

    /// Spec: a process-table walk that does not contain the caller's own
    /// pid is an error, while one that does passes through with its soft
    /// errors intact.
    ///
    /// Why: Stop and Delete find a session's processes in the table. A walk
    /// that silently came back empty (an unmounted `/proc`, a zero-size
    /// `sysctl` answer) found nothing to stop, so cleanup reported success
    /// having examined nothing; the caller is always in its own table, so
    /// its absence is the one cheap proof the walk did not happen. The
    /// refusal keeps the walk's per-process errors, which usually say why.
    #[farhelm_testtrace::test]
    fn a_snapshot_without_its_own_row_is_an_error() {
        let listed = |table: &[(u32, (u32, u64))], soft_errors: Vec<String>| ProcessListing {
            table: table.iter().copied().collect(),
            soft_errors,
            ..ProcessListing::default()
        };
        assert!(
            require_own_row(listed(&[], Vec::new()), 4242).is_err(),
            "an empty table must not read as \"nothing running\""
        );
        let refusal = require_own_row(
            listed(&[], vec!["pid 4242: permission denied".to_string()]),
            4242,
        )
        .expect_err("an empty table refuses whatever its soft errors");
        assert!(
            refusal.contains("pid 4242: permission denied"),
            "the refusal must say why the row was missing: {refusal}"
        );
        let many = (0..1000).map(|pid| format!("pid {pid}: denied")).collect();
        let refusal = require_own_row(listed(&[], many), 4242)
            .expect_err("an empty table refuses whatever its soft errors");
        assert!(
            refusal.contains("pid 2: denied; and 997 more") && !refusal.contains("pid 3: denied"),
            "a flood of per-process errors is summarized, not copied whole: {refusal}"
        );
        assert!(
            require_own_row(listed(&[(17, (1, 1_000))], Vec::new()), 4242).is_err(),
            "a table missing only the caller must still refuse"
        );
        let mut foreign = listed(&[(4242, (1, 1_000))], Vec::new());
        foreign.others.insert(4242);
        assert!(
            require_own_row(foreign, 4242).is_err(),
            "a walk that takes the caller for another user's process can't be trusted either"
        );
        let rows = [(4242, (1, 1_000)), (17, (4242, 2_000))];
        let passed = require_own_row(listed(&rows, vec!["pid 99: unreadable".to_string()]), 4242)
            .expect("a table containing the caller passes");
        assert_eq!(passed.table, rows.into_iter().collect());
        assert_eq!(passed.soft_errors, vec!["pid 99: unreadable".to_string()]);
    }

    /// `finished_exiting` tells a running process from one whose every
    /// thread has finished, on Linux and on macOS.
    ///
    /// Why: the desktop app waits on it before it starts a supervisor that
    /// needs the state directory a dying one held (`managed_supervisor`),
    /// and the two platforms answer it differently: a thread count on Linux,
    /// the zombie state on macOS, which rests on XNU closing a process's
    /// descriptors before it marks it a zombie. Pinned: this running test
    /// process is not finished; this process's pid with another start
    /// identity is, since that names a process that is no longer there; and
    /// a child that has exited but was not reaped yet is finished (so the
    /// wait never depends on whoever reaps it).
    #[farhelm_testtrace::test]
    fn finished_exiting_tells_a_running_process_from_an_exited_one() {
        let me = std::process::id();
        let (_, my_start, _) = read_process(me)
            .expect("reading this process must not error")
            .expect("this process exists");
        assert_eq!(
            finished_exiting(me, my_start),
            Ok(false),
            "a running process (this one) has not finished exiting"
        );
        assert_eq!(
            finished_exiting(me, my_start.wrapping_add(1)),
            Ok(true),
            "another start identity is a process that is no longer there"
        );

        let mut child = std::process::Command::new("/usr/bin/true")
            .spawn()
            .expect("fixture: spawning /usr/bin/true");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let child_start = loop {
            match read_process(child.id()).expect("reading the child must not error") {
                Some((_, start, ProcessState::Zombie)) => break start,
                Some(_) => {}
                None => panic!("fixture: the unreaped child vanished"),
            }
            assert!(
                std::time::Instant::now() < deadline,
                "fixture: the child never exited"
            );
            // sleep-ok: polling interval for the child's exit.
            std::thread::sleep(std::time::Duration::from_millis(10));
        };
        assert_eq!(
            finished_exiting(child.id(), child_start),
            Ok(true),
            "an exited child that was not reaped yet has finished exiting"
        );
        child.wait().expect("reaping the child");
    }

    /// This process must be able to find ITSELF in the table, with its own
    /// parent and a start time that matches what the single-pid read
    /// reports.
    ///
    /// The agreement between the two reads is the point. `sweep` records a
    /// start time from [`listing`] and re-checks it via [`read_process`]
    /// immediately before signaling; if a platform derived the two
    /// differently, every validated signal would be skipped and the sweep
    /// would silently stop killing anything while still reporting success.
    #[farhelm_testtrace::test]
    fn snapshot_and_single_reads_agree_about_this_process() {
        let me = std::process::id();
        let (stats, _) = snapshot().expect("this host's process table must be readable");
        let &(ppid, starttime) = stats
            .get(&me)
            .expect("the walk must contain the process performing it");
        let (single_ppid, single_starttime, state) = read_process(me)
            .expect("reading this process must not error")
            .expect("this process exists");
        assert_eq!(ppid, single_ppid, "both reads must report the same parent");
        assert_eq!(
            starttime, single_starttime,
            "both reads must derive start time identically, or every signal is skipped"
        );
        assert_eq!(state, ProcessState::Running);
    }

    /// A pid that cannot exist is `Ok(None)` — gone — and never an error.
    ///
    /// The distinction is the whole reason the return type is nested:
    /// `confirm_gone` counts `Ok(None)` as a process successfully reaped
    /// and treats `Err` as an unconfirmed kill that fails the stop, so
    /// collapsing them in either direction breaks a user-visible promise.
    #[farhelm_testtrace::test]
    fn an_impossible_pid_reads_as_gone_rather_than_as_an_error() {
        // Above every platform's pid_max, so it can never name a process.
        assert_eq!(read_process(u32::from(u16::MAX) * 1024 + 7), Ok(None));
    }

    /// The environment read must return the marker block the sweep matches
    /// on, for a process whose environment this test controls — the seam's
    /// end-to-end claim on whichever platform it runs.
    ///
    /// The child is the test binary itself in sleeper mode, not a system
    /// binary, and on macOS that choice is what the test MEANS: see
    /// [`super::sleeper`] for the platform-binary withholding that makes a
    /// `sh` child unreadable there, and the companion macOS test below
    /// that pins the withholding itself.
    #[farhelm_testtrace::test]
    fn a_childs_exec_time_environment_is_readable_as_nul_delimited_entries() {
        let mut child = sleeper::spawn(&[("FARHELM_PROCS_TEST_MARKER", "sentinel-value")]);
        let environ = read_environ(child.id()).expect("a child's environment must be readable");
        let found = environ
            .split(|&b| b == 0)
            .any(|entry| entry == b"FARHELM_PROCS_TEST_MARKER=sentinel-value");
        let _ = child.kill();
        let _ = child.wait();
        assert!(
            found,
            "the exec-time environment must come back as complete NUL-delimited entries"
        );
    }

    /// macOS 26+ withholds the ENVIRONMENT region of `KERN_PROCARGS2` for
    /// Apple platform binaries, even for a same-uid direct child: the
    /// fetch succeeds and answers argv-only. Observed on macOS 26.5.1
    /// (2026-08): a `/bin/sleep` child answered with `len` covering
    /// exactly argc + exec path + argv, while the same read of this test
    /// binary's own child returned the full environment.
    ///
    /// This pins a LIMITATION, deliberately: the sweep's marker scan
    /// cannot see a reparented descendant whose exec'd image is a platform
    /// binary (shells, chiefly), which is an accepted residual documented
    /// on `sweep::environ_markers_of` — the deferred follow-up is a
    /// session-id membership channel. If the marker assertion fails, Apple has
    /// started returning environments for platform binaries again: good
    /// news, and the cue to update that documentation rather than a bug.
    /// Only successful reads after the sleep argv is visible count: failed
    /// observations or the pre-exec image cannot establish withholding.
    #[cfg(target_os = "macos")]
    #[farhelm_testtrace::test]
    fn a_platform_binary_childs_environment_is_withheld_on_modern_macos() {
        let mut child = std::process::Command::new("/bin/sleep")
            .arg("30")
            .env("FARHELM_PROCS_TEST_MARKER", "sentinel-value")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawning /bin/sleep");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let mut marker_seen = false;
        let mut exec_seen = false;
        let mut observations = 0;
        while std::time::Instant::now() < deadline {
            // argv is the exec boundary for this silent child. Environment
            // reads made before it cannot prove anything about /bin/sleep.
            if !exec_seen {
                exec_seen = read_process_argv(child.id()).is_some_and(|argv| {
                    argv.len() == 2 && argv[0].ends_with(b"sleep") && argv[1] == b"30"
                });
            }
            if exec_seen {
                if let Some(environ) = read_environ(child.id()) {
                    observations += 1;
                    marker_seen = environ
                        .split(|&b| b == 0)
                        .any(|entry| entry == b"FARHELM_PROCS_TEST_MARKER=sentinel-value");
                    if marker_seen {
                        break;
                    }
                }
            }
            // sleep-ok: poll for post-exec argv and then sample successful environment reads across the withholding observation window.
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let still_running = child
            .try_wait()
            .expect("observe child before cleanup")
            .is_none();
        let _ = child.kill();
        let _ = child.wait();
        assert!(exec_seen, "never observed /bin/sleep's post-exec argv");
        assert!(observations > 0, "no successful post-exec environment read");
        assert!(
            still_running,
            "the platform child exited during observation"
        );
        assert!(
            !marker_seen,
            "macOS returned a platform binary's environment — the withholding this test \
             pins has been lifted; update the marker-scan residual docs accordingly"
        );
    }

    /// The argv parser's contract in one pass: exactly `argc`
    /// NUL-terminated entries after the exec path and its padding, with
    /// the environment region left for the environ parser.
    ///
    /// Why this test matters: this is the entry-point evidence the later
    /// per-kind proofs match against. An off-by-one in the padding skip
    /// or the argc loop would shift every entry — matching the WRONG
    /// argv[0] to a runtime — while still returning `Some`, the failure
    /// direction no caller could detect.
    #[farhelm_testtrace::test]
    fn procargs2_argv_parsing_yields_exactly_argc_entries() {
        let buf = procargs2(
            &["thing", "--flag", "value"],
            &["PATH=/bin", "FARHELM_SESSION_ID=abc-123"],
            7,
        );
        let argv = parse_procargs2_argv(&buf).expect("a well-formed buffer must parse");
        let argv: Vec<&[u8]> = argv.iter().map(Vec::as_slice).collect();
        assert_eq!(
            argv,
            [
                b"thing".as_slice(),
                b"--flag".as_slice(),
                b"value".as_slice()
            ]
        );
    }

    /// Truncation and over-budget argv are refused as evidence, never
    /// returned as a prefix.
    ///
    /// Why this test matters: the two failure directions have opposite
    /// safety properties. Returning the readable prefix as the whole argv
    /// would let a cut-short observation match an entry point the full
    /// command line never named; `None` forces the proof to treat the
    /// evidence as missing instead.
    #[farhelm_testtrace::test]
    fn procargs2_argv_parsing_refuses_truncation_and_over_budget_reads() {
        let buf = procargs2(&["thing", "--flag"], &["PATH=/bin"], 3);
        // Cut mid-second-entry ("--fl" with no terminator after it): the
        // parser must not return ["thing"]. The cut point is computed
        // from the layout — argc, exec path, padding, first entry —
        // rather than from the buffer end, which would land in the
        // environment region the argv parser never reads.
        let cut = 4 + "/usr/bin/thing\0".len() + 3 + "thing\0".len() + "--fl".len();
        assert_eq!(&buf[cut - 4..cut], b"--fl");
        assert!(
            parse_procargs2_argv(&buf[..cut]).is_none(),
            "a buffer ending mid-argv is truncated evidence, not a one-entry argv"
        );
        // argc claiming more entries than the buffer holds: same refusal.
        let mut greedy = 9i32.to_ne_bytes().to_vec();
        greedy.extend_from_slice(&buf[4..]);
        assert!(
            parse_procargs2_argv(&greedy).is_none(),
            "a greedy argc must not invent entries past the buffer"
        );
        // Structurally unusable buffers answer None, like the environ
        // parser's rejection test pins for its region.
        assert!(parse_procargs2_argv(b"").is_none());
        assert!(parse_procargs2_argv(b"\x01\x00").is_none());
        let over = procargs2(&["thing"], &[], 1);
        // Splice an over-budget second entry into the ARGV region (argc
        // 2): the parser must refuse the total, not return the readable
        // prefix. Appending past the environ region would not exercise
        // the cap at all, since the parser stops after argc entries.
        let mut over_argv = (2i32).to_ne_bytes().to_vec();
        over_argv.extend_from_slice(&over[4..]);
        let insert_at = over_argv.len();
        over_argv.extend(std::iter::repeat_n(b'x', MAX_ARGV_BYTES_PER_PROCESS));
        over_argv.push(0);
        assert!(insert_at > 4, "the splice must land past the header");
        assert!(
            parse_procargs2_argv(&over_argv).is_none(),
            "an argv total past the per-process cap is refused, not returned"
        );
    }

    /// The live argv reader returns exactly this test process's own command
    /// line, every argument and nothing else — the reader's end-to-end claim
    /// on whichever platform it runs.
    ///
    /// Why this test matters: the synthetic parser tests above pin the
    /// format, but only a live read proves the platform fetch feeds the
    /// parser the right region (argv, not environ, not the exec path).
    /// Reading the test process itself keeps the fixture premise inside
    /// the test's own lifetime: no child to reap, no lifetime to race.
    #[farhelm_testtrace::test]
    fn a_process_argv_read_returns_the_live_command_line() {
        let me = std::process::id();
        let argv = read_process_argv(me).expect("a live same-uid process must expose argv");
        let own: Vec<Vec<u8>> = std::env::args_os()
            .map(std::os::unix::ffi::OsStringExt::into_vec)
            .collect();
        assert_eq!(argv, own);
    }

    /// Anchoring the live test process's collected ancestry at the process
    /// itself yields a one-edge chain with image and argv evidence attached.
    ///
    /// Why this test matters: collecting and anchoring are the mechanics
    /// every per-kind proof builds on, and a single-edge chain exercises
    /// their whole contract — reporter token check, live-state requirement,
    /// image capture, argv capture, termination at the root — without a
    /// fixture terminal whose lifetime the test would have to defend.
    #[farhelm_testtrace::test]
    fn the_shared_walk_attributes_a_live_process_to_itself() {
        let me = std::process::id();
        let peer = ProcessIdentity::read(me).expect("this process is live");
        let ancestry = collect_ancestry(peer).expect("a live process collects its ancestry");
        let me_alone = TerminalAnchor {
            pid: me,
            start: Some(peer.start),
        };
        let chain = anchor_chain(&ancestry.links, None, me_alone)
            .expect("a live process anchors at itself");
        assert_eq!(
            chain.len(),
            1,
            "no ancestors are climbed past the terminal root"
        );
        let link = &chain[0];
        assert_eq!(link.pid, me);
        assert_eq!(link.start, peer.start);
        assert!(!link.exe.is_empty(), "the image is required evidence");
        assert!(
            link.argv.as_ref().is_some_and(|argv| !argv.is_empty()),
            "a live same-uid process must expose argv evidence"
        );
    }

    /// Spec: collection starts at the reporter, which must still be the
    /// process the caller observed, and climbs past it with evidence.
    ///
    /// Why: the hook collects its own ancestry with no terminal root to stop at, so
    /// collection must carry the reporter's identity check on its own; a
    /// recycled pid answering for the reporter would otherwise lend its
    /// ancestry to a report it never made.
    #[farhelm_testtrace::test]
    fn collection_starts_at_the_live_reporter_and_climbs() {
        let me = std::process::id();
        let peer = ProcessIdentity::read(me).expect("this process is live");
        let parent = read_process(me)
            .expect("read this process")
            .expect("this process is listed")
            .0;
        assert!(
            ProcessIdentity::read(parent).is_some() && imp::process_exe(parent).is_ok(),
            "fixture premise: the test runner's parent is live and its image readable"
        );
        let chain = collect_ancestry(peer)
            .expect("a live process collects its ancestry")
            .links;
        assert_eq!(chain[0].pid, me);
        assert_eq!(chain[0].start, peer.start);
        assert_eq!(
            chain[1].pid, parent,
            "collection climbs to the reporter's parent"
        );
        let stale = ProcessIdentity {
            pid: me,
            start: peer.start.wrapping_add(1),
        };
        let error = collect_ancestry(stale).expect_err("a recycled reporter refuses");
        assert!(error.contains("identity changed"), "{error}");
    }

    /// Spec: collecting a live process's ancestry and anchoring it at an
    /// ancestor keeps the chain from the reporter up to that ancestor, and
    /// anchoring at a pid outside the ancestry refuses as unattributable.
    ///
    /// Why: this is the composition every dropped report goes through (the
    /// hook collects, the supervisor anchors), run against real processes
    /// rather than synthetic links.
    #[farhelm_testtrace::test]
    fn the_live_walk_stops_at_the_terminal_root_and_refuses_strangers() {
        let me = std::process::id();
        let peer = ProcessIdentity::read(me).expect("this process is live");
        let parent = read_process(me).expect("read").expect("listed").0;
        let walk = |root: u32| {
            let ancestry = collect_ancestry(peer)?;
            let anchor = TerminalAnchor {
                pid: root,
                start: None,
            };
            anchor_chain(&ancestry.links, ancestry.ended.as_deref(), anchor)
                .map(<[ChainLink]>::to_vec)
        };
        let chain = walk(parent).expect("the parent is in the ancestry");
        assert_eq!(
            chain.iter().map(|link| link.pid).collect::<Vec<_>>(),
            [me, parent]
        );
        let mut stranger = crate::procs::sleeper::spawn(&[]);
        let refused = walk(stranger.id());
        let _ = stranger.kill();
        let _ = stranger.wait();
        let error = refused.expect_err("a process outside the ancestry is not its terminal root");
        assert!(error.starts_with(NOT_ATTRIBUTABLE), "{error}");
    }

    /// A synthetic five-link ancestry, each link the child of the next:
    /// reporter 12, trampoline 11, runtime 10 as the terminal's root
    /// process, then the terminal host running the terminal (9) and its
    /// parent 8 above it, which collection gathers because it cannot know
    /// where the terminal's root is.
    fn ancestry_above_a_root() -> Vec<ChainLink> {
        let mut chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(11, "/bin/sh", &["/bin/sh", "-c", "farhelm internal hook"]),
            corridor_link(10, "/opt/agent/bin/agent", &["agent"]),
            corridor_link(
                9,
                "/opt/test/bin/farhelm",
                &["farhelm", "internal", "terminal-host"],
            ),
            corridor_link(8, "/usr/lib/systemd/systemd", &["systemd", "--user"]),
        ];
        for link in &mut chain {
            link.ppid = link.pid - 1;
        }
        chain
    }

    /// The anchor of [`ancestry_above_a_root`]'s root process while alive.
    const LIVE_ROOT: TerminalAnchor = TerminalAnchor {
        pid: 10,
        start: Some(10_000),
    };

    /// Spec: collection keeps a link for a terminal host whose image can't be
    /// read, with an empty image and its command line, and stops there. For
    /// any other process whose image can't be read it stops below that
    /// process. Both say why they stopped, and a host whose image reads
    /// normally keeps it.
    ///
    /// Why: an update replaces Farhelm's program file under hosts that keep
    /// running. If their image can then not be read, the host's link is the
    /// only thing that ties a report to its launch once the session has lost
    /// its terminal. A link without an image for any other process would say
    /// nothing, and the chain must not climb past a process it could not
    /// identify.
    #[farhelm_testtrace::test]
    fn only_a_host_keeps_its_link_when_its_image_cannot_be_read() {
        // A shell whose command line ends like a host's stands in for the host.
        // Its child prints its own pid, so by then it runs its final image,
        // and both end when their stdin closes. The last command keeps the
        // outer shell from replacing itself with the child.
        const SOCKET: &str = "/nonexistent/hosts/ABCDEFGH";
        const SCRIPT: &str = "sh -c 'echo $$; read done'; :";
        for (words, kept) in [
            (&["--socket", SOCKET][..], true),
            (&["--socket", "relative/ABCDEFGH"], false),
            (&["--state", SOCKET], false),
        ] {
            let mut parent = std::process::Command::new("sh")
                .args(["-c", SCRIPT, "sh"])
                .args(words)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .expect("a shell");
            let mut child = String::new();
            std::io::BufRead::read_line(
                &mut std::io::BufReader::new(parent.stdout.take().expect("its stdout")),
                &mut child,
            )
            .expect("the child's pid");
            let child: u32 = child.trim().parse().expect("a pid");
            let reporter = ProcessIdentity::read(child).expect("the running child");
            let host = parent.id();
            let unreadable = |pid| {
                if pid == host {
                    Err(format!("reading process {pid} executable: gone"))
                } else {
                    imp::process_exe(pid)
                }
            };
            let cut = collect_ancestry_with(reporter, unreadable);
            let whole = collect_ancestry(reporter);
            drop(parent.stdin.take());
            parent.wait().expect("the shell ends");

            let cut = cut.expect("the reporter is readable");
            assert_eq!(cut.links[0].pid, child, "{words:?}");
            assert_eq!(cut.links.len(), if kept { 2 } else { 1 }, "{words:?}");
            assert!(
                cut.ended.as_deref().is_some_and(|why| why.contains("gone")),
                "{words:?}: {:?}",
                cut.ended
            );
            if kept {
                let link = &cut.links[1];
                assert_eq!((link.pid, link.exe.as_slice()), (host, &b""[..]));
                let anchor = anchor_below_host(&cut.links, None, std::ffi::OsStr::new("ABCDEFGH"));
                assert_eq!(
                    anchor.expect("the link still names the socket"),
                    TerminalAnchor {
                        pid: child,
                        start: Some(reporter.start)
                    }
                );
            }
            let whole = whole.expect("the reporter is readable");
            assert_eq!(whole.links[1].pid, host, "{words:?}");
            assert!(!whole.links[1].exe.is_empty(), "{words:?}");
        }
    }

    /// Spec: without a terminal, the root is the link directly below the first
    /// host, from the reporter up, that names the socket. There is no root
    /// when no link names it, when the reporter itself does, and when the link
    /// below the host is not its child.
    ///
    /// Why: this is all that ties such a report to its launch. The chain can
    /// come from a file, and [`anchor_chain`] reads nothing above the root, so
    /// a host that is not the root's parent would otherwise pass.
    #[farhelm_testtrace::test]
    fn a_recorded_socket_anchors_the_link_below_its_host() {
        let mut chain = ancestry_above_a_root();
        let argv = |path: &str| {
            Some(
                ["farhelm", "internal", "terminal-host", "--socket", path]
                    .map(|word| word.as_bytes().to_vec())
                    .to_vec(),
            )
        };
        chain[3].argv = argv("/state/hosts/ABCDEFGH");
        let name = std::ffi::OsStr::new("ABCDEFGH");
        let found = anchor_below_host(&chain, None, name).expect("the host is in the chain");
        assert_eq!(found, LIVE_ROOT);
        assert!(anchor_chain(&chain, None, found).is_ok());

        let other = std::ffi::OsStr::new("HGFEDCBA");
        let error = anchor_below_host(&chain, Some("the walk stopped"), other)
            .expect_err("no link names that socket");
        assert!(error.starts_with(NOT_ATTRIBUTABLE), "{error}");
        assert!(error.contains("the walk stopped"), "{error}");

        let mut gap = chain.clone();
        gap[2].ppid = 77;
        assert!(anchor_below_host(&gap, None, name).is_err());

        chain[0].argv = argv("/state/hosts/ABCDEFGH");
        assert!(
            anchor_below_host(&chain, None, name).is_err(),
            "nothing is below the reporter"
        );
    }

    /// Spec: anchoring keeps the chain from the reporter through the
    /// terminal root process, matched by pid and start token while the root
    /// process is alive and by pid alone once it has exited.
    ///
    /// Why: the anchor is what ties recorded evidence to one launch. Every
    /// launch runs a new root process, so a chain collected under an
    /// earlier launch names another pid (or the same pid with another
    /// start token) and must not attribute to this one.
    #[farhelm_testtrace::test]
    fn anchoring_keeps_the_chain_up_to_the_launch_root() {
        let chain = ancestry_above_a_root();
        let kept = anchor_chain(&chain, None, LIVE_ROOT).expect("the live root anchors");
        assert_eq!(
            kept.iter().map(|link| link.pid).collect::<Vec<_>>(),
            [12, 11, 10]
        );
        let dead = TerminalAnchor {
            pid: 10,
            start: None,
        };
        let kept = anchor_chain(&chain, None, dead).expect("a dead root anchors by pid");
        assert_eq!(kept.len(), 3);
        let recycled = TerminalAnchor {
            pid: 10,
            start: Some(10_001),
        };
        let error = anchor_chain(&chain, None, recycled).expect_err("another launch's root");
        assert!(error.contains("cannot be attributed"), "{error}");
        let elsewhere = TerminalAnchor {
            pid: 7,
            start: None,
        };
        let error = anchor_chain(
            &chain[..2],
            Some("the hook ancestry is no longer live"),
            elsewhere,
        )
        .expect_err("a chain that never reached the root refuses");
        assert!(error.starts_with(NOT_ATTRIBUTABLE), "{error}");
        assert!(
            error.contains("no longer live"),
            "why collection stopped is kept as context: {error}"
        );
        let deep: Vec<ChainLink> = (0..=MAX_ATTRIBUTION_ANCESTORS as u32)
            .map(|i| {
                let mut link = corridor_link(1000 - i, "/bin/sh", &["sh"]);
                link.ppid = 999 - i;
                link
            })
            .collect();
        let past_depth = TerminalAnchor {
            pid: deep[MAX_ATTRIBUTION_ANCESTORS].pid,
            start: None,
        };
        let error = anchor_chain(&deep, None, past_depth).expect_err("a root past the depth bound");
        assert!(error.starts_with(NOT_ATTRIBUTABLE), "{error}");
    }

    /// Spec: an anchored chain must be one unbroken line of parents with no
    /// pid twice.
    ///
    /// Why: Claude selects its emitter and correction ancestors by position,
    /// and a chain read from a report file is input, not collection's own
    /// output. A gap or repeat would invent a parent relationship on which
    /// attribution and the durable emitter pin cannot safely rely.
    #[farhelm_testtrace::test]
    fn anchoring_refuses_a_broken_or_looping_chain() {
        let mut gap = ancestry_above_a_root();
        gap[0].ppid = 99;
        let error = anchor_chain(&gap, None, LIVE_ROOT).expect_err("a gap refuses");
        assert!(error.contains("unbroken chain"), "{error}");
        let mut repeat = ancestry_above_a_root();
        repeat[1] = repeat[0].clone();
        repeat[1].ppid = 10;
        repeat[0].ppid = 12;
        let error = anchor_chain(&repeat, None, LIVE_ROOT).expect_err("a repeat refuses");
        assert!(error.contains("unbroken chain"), "{error}");
    }

    /// Spec: the walk's command-line budget is judged over the anchored
    /// slice only: evidence above the terminal root never refuses a report, while
    /// evidence below it does, and so does one link over the per-process
    /// budget.
    ///
    /// Why: collection gathers ancestors above the terminal's root (the
    /// process running the terminal, the service manager) whose command lines say nothing about the
    /// report. Counting them would let an unrelated long command line
    /// refuse a valid report, and not counting the reporter's side would
    /// let a denial-of-observation through.
    #[farhelm_testtrace::test]
    fn the_argv_budget_covers_only_the_anchored_slice() {
        let oversized = "x".repeat(MAX_ARGV_BYTES_PER_PROCESS);
        let many: Vec<&str> = std::iter::repeat_n(oversized.as_str(), 17).collect();
        let mut above = ancestry_above_a_root();
        above[4].argv = Some(many.iter().map(|arg| arg.as_bytes().to_vec()).collect());
        assert!(anchor_chain(&above, None, LIVE_ROOT).is_ok());
        let mut one_long = ancestry_above_a_root();
        one_long[1].argv = Some(vec![oversized.as_bytes().to_vec(); 2]);
        let error =
            anchor_chain(&one_long, None, LIVE_ROOT).expect_err("over the per-process budget");
        assert!(error.contains("per-process evidence budget"), "{error}");
        // Seventeen trampolines of exactly one per-process budget each sit
        // below the root: no single link is over, the slice as a whole is.
        let mut many_links: Vec<ChainLink> = (0..17u32)
            .map(|i| {
                let mut link = corridor_link(100 - i, "/bin/sh", &[oversized.as_str()]);
                link.ppid = 99 - i;
                link
            })
            .collect();
        many_links.push(corridor_link(83, "/opt/agent/bin/agent", &["agent"]));
        let root = TerminalAnchor {
            pid: 83,
            start: None,
        };
        let error = anchor_chain(&many_links, None, root).expect_err("over the walk budget");
        assert!(error.contains("attribution budget"), "{error}");
    }

    /// Spec: collection keeps the links from the reporter up to the first
    /// one that changed while it was observed, and nothing above it.
    ///
    /// Why: a process that exec'd or exited mid-collection no longer is the
    /// process the chain describes. Cutting there keeps a change far above
    /// the terminal root harmless while a change at or below it drops the
    /// root, which anchoring then refuses.
    #[farhelm_testtrace::test]
    fn a_link_that_changed_cuts_the_chain_below_it() {
        let chain = ancestry_above_a_root();
        let above_root = unchanged_prefix(&chain, |link| link.pid != 9);
        assert_eq!(above_root, 3);
        assert!(anchor_chain(&chain[..above_root], None, LIVE_ROOT).is_ok());
        let below_root = unchanged_prefix(&chain, |link| link.pid != 11);
        assert_eq!(below_root, 1);
        assert!(anchor_chain(&chain[..below_root], None, LIVE_ROOT).is_err());
        assert_eq!(unchanged_prefix(&chain, |link| link.pid != 12), 0);
    }

    /// Spec: a relative OMP entry spelling resolves against the working
    /// directory the chain recorded for that process.
    ///
    /// Why: a recorded chain is read after the process it describes may
    /// have exited, so resolution cannot fall back to the live process's
    /// working directory; without the recorded one, a launch that named its
    /// entry relatively would stop attributing.
    #[farhelm_testtrace::test]
    fn a_relative_omp_entry_resolves_against_the_recorded_working_directory() {
        let scratch = farhelm_teststate::tempdir().expect("fixture directory");
        let relative = "node_modules/@oh-my-pi/pi-coding-agent/dist/cli.js";
        let entry = scratch.path().join(relative);
        std::fs::create_dir_all(entry.parent().expect("bundle parent")).expect("bundle layout");
        std::fs::write(&entry, b"fixture entry").expect("entry file");
        let cwd = os_bytes(scratch.path());
        let resolved = resolved_omp_entry(Some(&cwd), relative.as_bytes())
            .expect("the relative spelling resolves");
        assert!(is_omp_bundle_entry(&resolved), "{resolved:?}");
        assert!(
            resolved_omp_entry(None, b"./cli.js").is_none(),
            "a relative spelling without a recorded directory resolves to nothing"
        );
    }

    /// Spec: OMP's corridor resolves a Bun runtime's relative entry spelling
    /// against the working directory recorded on that link.
    ///
    /// Why: the corridor reads a recorded chain, not live processes; this
    /// pins that it uses the emitter link's own recorded directory.
    #[farhelm_testtrace::test]
    fn the_omp_corridor_reads_the_recorded_working_directory() {
        let scratch = farhelm_teststate::tempdir().expect("fixture directory");
        let relative = "node_modules/@oh-my-pi/pi-coding-agent/dist/cli.js";
        let entry = scratch.path().join(relative);
        std::fs::create_dir_all(entry.parent().expect("bundle parent")).expect("bundle layout");
        std::fs::write(&entry, b"fixture entry").expect("entry file");
        let mut runtime = corridor_link(11, "/opt/bun/bin/bun", &["bun", relative]);
        runtime.cwd = Some(os_bytes(scratch.path()));
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            runtime,
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect("the relative entry admits through the recorded directory");
        assert_eq!(emitter.pid, 11);
    }

    /// One synthetic chain link: pid/start are distinct per link so an
    /// admitted emitter is identifiable as the intended process, and argv
    /// is spelled as the kernel would capture it (argv[0] is the invocation
    /// spelling, which may differ from the executable image).
    fn corridor_link(pid: u32, exe: &str, argv: &[&str]) -> ChainLink {
        ChainLink {
            pid,
            ppid: 0,
            start: u64::from(pid) * 1_000,
            exe: exe.as_bytes().to_vec(),
            argv: Some(argv.iter().map(|arg| arg.as_bytes().to_vec()).collect()),
            cwd: None,
        }
    }

    fn corridor_link_no_argv(pid: u32, exe: &str) -> ChainLink {
        ChainLink {
            pid,
            ppid: 0,
            start: u64::from(pid) * 1_000,
            exe: exe.as_bytes().to_vec(),
            argv: None,
            cwd: None,
        }
    }

    /// The installed hook command, as the kernel captures it on the
    /// reporter: the executable spelling plus the verb sequence. Vendors
    /// run this string through a shell, so the same spelling appears both
    /// on direct children and inside a trampoline's `-c` command.
    fn hook_argv() -> Vec<&'static str> {
        vec![
            "/opt/test/bin/farhelm",
            "internal",
            "hook",
            "--vendor",
            "codex",
        ]
    }

    /// The direct-child shape every production hook takes: no
    /// intermediary between the reporter and the runtime.
    ///
    /// The first process above a direct hook stays the emitter under the
    /// shared positional rule.
    #[farhelm_testtrace::test]
    fn a_direct_hook_child_of_the_runtime_is_admitted() {
        let chain = vec![
            corridor_link(11, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(10, "/opt/test/bin/codex", &["codex"]),
        ];
        let emitter = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("a direct hook child must be admitted");
        assert_eq!(
            emitter.emitter.pid, 10,
            "the emitter is the one Codex image"
        );
        assert_eq!(emitter.emitter.start, 10_000);
        assert!(emitter.ancestors.is_empty());
    }

    /// The vendor shape: `sh -c` directly invoking the hook command. Both
    /// vendors run hook commands through a shell, so refusing this would
    /// refuse production.
    #[farhelm_testtrace::test]
    fn a_shell_trampoline_invoking_only_the_hook_is_admitted() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(
                11,
                "/bin/sh",
                &[
                    "sh",
                    "-c",
                    "/opt/test/bin/farhelm internal hook --vendor codex",
                ],
            ),
            corridor_link(10, "/opt/test/bin/codex", &["codex"]),
        ];
        let emitter = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("a hook trampoline must be admitted");
        assert_eq!(emitter.emitter.pid, 10);
    }

    /// A shell above Codex is launch ancestry, including when it is the
    /// terminal root.
    /// The emitter remains the native Codex below it; the shell does not need
    /// the hook-side trampoline shape.
    #[farhelm_testtrace::test]
    fn a_wrapper_above_the_runtime_is_the_root_anchor_not_an_intermediary() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(11, "/opt/test/bin/codex", &["codex"]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("the root anchor can be a wrapper");
        assert_eq!(attribution.emitter.pid, 11);
        assert_eq!(attribution.ancestors[0].pid, 10);
    }

    /// Launch ancestry above the emitter may contain arbitrary intermediaries.
    /// Package managers and shells there launch Codex rather than report for it;
    /// the durable admission pin supplies the nested-process boundary.
    #[farhelm_testtrace::test]
    fn a_package_wrapper_above_codex_is_launch_ancestry() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(12, "/opt/test/bin/codex", &["codex"]),
            corridor_link(11, "/usr/bin/node", &["node", "codex.js"]),
            corridor_link(10, "/bin/bash", &["bash", "launch.sh"]),
        ];
        let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("launch wrappers above the emitter are accepted");
        assert_eq!(attribution.emitter.pid, 12);
        assert_eq!(
            attribution
                .ancestors
                .iter()
                .map(|link| link.pid)
                .collect::<Vec<_>>(),
            [11, 10]
        );
    }

    /// A reporter that is not the hook invocation cannot report, even with
    /// a clean chain behind it: anything holding the socket credential
    /// could otherwise speak the protocol directly.
    #[farhelm_testtrace::test]
    fn a_reporter_without_hook_shape_is_refused() {
        for argv in [
            vec!["/opt/test/bin/farhelm"],
            vec!["/opt/test/bin/farhelm", "internal"],
            vec!["/opt/test/bin/farhelm", "agent", "instructions"],
            vec!["codex"],
        ] {
            let chain = vec![
                corridor_link(11, "/opt/test/bin/farhelm", &argv),
                corridor_link(10, "/opt/test/bin/codex", &["codex"]),
            ];
            let refusal = positional_corridor(&chain, PositionalReporter::BuiltIn)
                .expect_err("a non-hook reporter must be refused");
            assert!(
                refusal.contains("supported hook invocation"),
                "the diagnostic must name the missing hook shape: {refusal}"
            );
        }
    }

    /// Missing reporter argv is missing evidence, not a pass: the shape
    /// cannot be established without it.
    #[farhelm_testtrace::test]
    fn a_reporter_without_readable_argv_is_refused() {
        let chain = vec![
            corridor_link_no_argv(11, "/opt/test/bin/farhelm"),
            corridor_link(10, "/opt/test/bin/codex", &["codex"]),
        ];
        let refusal = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect_err("missing reporter argv must be refused");
        assert!(refusal.contains("supported hook invocation"), "{refusal}");
    }

    /// An interactive shell runs the hook itself. Attributing its report
    /// to the Codex ancestor would let it bypass that ancestor's process pin.
    #[farhelm_testtrace::test]
    fn an_interactive_shell_is_the_emitter() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(12, "/bin/bash", &["bash"]),
            corridor_link(
                11,
                "/bin/sh",
                &["sh", "-c", "farhelm internal hook --vendor codex"],
            ),
            corridor_link(10, "/opt/test/bin/codex", &["codex"]),
        ];
        let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("the shell ran the hook");
        assert_eq!(attribution.emitter.pid, 12);
    }

    /// A shell script that invokes the hook reports for its own process.
    /// Only the simple hook invocation can pass through to the ancestor.
    #[farhelm_testtrace::test]
    fn a_shell_running_a_script_is_the_emitter() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(11, "/bin/sh", &["sh", "/tmp/reporter.sh"]),
            corridor_link(10, "/opt/test/bin/codex", &["codex"]),
        ];
        let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("the script's shell ran the hook");
        assert_eq!(attribution.emitter.pid, 11);
    }

    /// A chained `-c` command owns its report. Mentioning the hook cannot
    /// transfer the report to the process above the shell.
    #[farhelm_testtrace::test]
    fn a_chained_shell_command_is_the_emitter() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(
                11,
                "/bin/sh",
                &[
                    "sh",
                    "-c",
                    "echo ready; farhelm internal hook --vendor codex",
                ],
            ),
            corridor_link(10, "/opt/test/bin/codex", &["codex"]),
        ];
        let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("the chained shell ran the hook");
        assert_eq!(attribution.emitter.pid, 11);
    }

    /// A hook-first `-c` command with a redirection and a second command
    /// still runs other shell syntax after the hook: the word splitter
    /// sees the hook in the first three words and nothing wrong, but the
    /// shell executes the redirection and the chained command too. The
    /// trampoline must be exactly one simple command.
    #[farhelm_testtrace::test]
    fn a_hook_first_chained_shell_command_is_the_emitter() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(
                11,
                "/bin/sh",
                &[
                    "sh",
                    "-c",
                    "/opt/test/bin/farhelm internal hook --vendor codex < /tmp/child-report.json; printf done",
                ],
            ),
            corridor_link(10, "/opt/test/bin/codex", &["codex"]),
        ];
        let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("the chained shell ran the hook");
        assert_eq!(attribution.emitter.pid, 11);
    }

    /// A redirection alone is executable shell syntax beyond the hook:
    /// the same single command with its stdin replaced is not the
    /// supported simple command.
    #[farhelm_testtrace::test]
    fn a_hook_command_with_a_redirection_is_the_emitter() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(
                11,
                "/bin/sh",
                &[
                    "sh",
                    "-c",
                    "/opt/test/bin/farhelm internal hook --vendor codex < /tmp/child-report.json",
                ],
            ),
            corridor_link(10, "/opt/test/bin/codex", &["codex"]),
        ];
        let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("the redirecting shell ran the hook");
        assert_eq!(attribution.emitter.pid, 11);
    }

    /// A substitution inside `-c` runs a second command to build the
    /// hook's surroundings. Word splitting hides it inside one word; the
    /// syntax scan must still see the `$`.
    #[farhelm_testtrace::test]
    fn a_hook_command_with_a_substitution_is_the_emitter() {
        for command in [
            "/opt/test/bin/farhelm internal hook --vendor $(printf codex)",
            "/opt/test/bin/farhelm internal hook --vendor `printf codex`",
            "/opt/test/bin/farhelm internal hook --vendor \"$(printf codex)\"",
            "/opt/test/bin/farhelm internal hook --vendor codex | tee /tmp/hook.log",
        ] {
            let chain = vec![
                corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
                corridor_link(11, "/bin/sh", &["sh", "-c", command]),
                corridor_link(10, "/opt/test/bin/codex", &["codex"]),
            ];
            let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
                .expect("the shell ran the hook");
            assert_eq!(attribution.emitter.pid, 11, "{command}");
        }
    }

    /// Metacharacters inside a quoted executable path are literal path
    /// characters, not shell syntax: a trampoline whose quoted path
    /// contains `;` must still be admitted, or installs under
    /// punctuation-bearing directories would break. Both quote styles
    /// protect; only double quotes still expand `$` and backquotes.
    #[farhelm_testtrace::test]
    fn a_trampoline_with_a_quoted_path_holding_metacharacters_is_admitted() {
        for command in [
            "\"/opt/test/bin with;weird/farhelm\" internal hook --vendor codex",
            "'/opt/test/bin$weird/farhelm' internal hook --vendor codex",
        ] {
            let chain = vec![
                corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
                corridor_link(11, "/bin/sh", &["sh", "-c", command]),
                corridor_link(10, "/opt/test/bin/codex", &["codex"]),
            ];
            let emitter = positional_corridor(&chain, PositionalReporter::BuiltIn)
                .expect("a quoted-path trampoline must be admitted: {command}");
            assert_eq!(emitter.emitter.pid, 10);
        }
    }

    /// A non-shell intermediary owns its report even if its image is another
    /// known runtime. A Codex ancestor's pin still protects its conversation.
    #[farhelm_testtrace::test]
    fn another_runtime_between_reporter_and_foreground_is_the_emitter() {
        for exe in ["/opt/test/bin/claude", "/usr/local/bin/node"] {
            let chain = vec![
                corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
                corridor_link(11, exe, &[exe, "--run", "harness"]),
                corridor_link(10, "/opt/test/bin/codex", &["codex"]),
            ];
            let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
                .expect("the intermediary ran the hook");
            assert_eq!(attribution.emitter.pid, 11, "{exe}");
        }
    }

    /// A resident launcher named codex must not be mistaken for the emitter.
    /// Retain it as an ancestor so child-first admission can later correct.
    #[farhelm_testtrace::test]
    fn a_second_codex_image_is_recorded_as_an_ancestor() {
        let direct = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(12, "/opt/test/bin/codex", &["codex"]),
            corridor_link(11, "/opt/test/bin/codex", &["codex"]),
        ];
        let mut trampoline = direct.clone();
        trampoline.insert(
            1,
            corridor_link(
                14,
                "/bin/sh",
                &[
                    "sh",
                    "-c",
                    "/opt/test/bin/farhelm internal hook --vendor codex",
                ],
            ),
        );
        for chain in [direct, trampoline] {
            let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
                .expect("the inner Codex emitted this hook");
            assert_eq!(
                attribution.emitter,
                ProcessIdentity {
                    pid: 12,
                    start: 12_000
                }
            );
            assert_eq!(
                attribution.ancestors,
                [ProcessIdentity {
                    pid: 11,
                    start: 11_000
                }]
            );
        }
    }

    /// A renamed Codex remains the reporting process after the hook
    /// trampoline is skipped, even when a different process is the terminal root.
    #[farhelm_testtrace::test]
    fn a_renamed_codex_image_can_emit_the_hook() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link(
                11,
                "/bin/sh",
                &["sh", "-c", "farhelm internal hook --vendor codex"],
            ),
            corridor_link(10, "/opt/test/bin/codex-versioned", &["codex-versioned"]),
            corridor_link(9, "/bin/bash", &["bash", "resident-launcher.sh"]),
        ];
        let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("the first non-trampoline is Codex");
        assert_eq!(attribution.emitter.pid, 10);
        assert_eq!(attribution.ancestors[0].pid, 9);
    }

    /// Without argv, the first shell cannot prove that it is a trampoline.
    /// Attribute it independently so the ancestor's pin remains meaningful.
    #[farhelm_testtrace::test]
    fn a_shell_without_readable_argv_is_the_emitter() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &hook_argv()),
            corridor_link_no_argv(11, "/bin/sh"),
            corridor_link(10, "/opt/test/bin/codex", &["codex"]),
        ];
        let attribution = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("the shell is an emitter");
        assert_eq!(attribution.emitter.pid, 11);
    }

    /// Versioned images can report when the process that ran the hook uses
    /// its own backend. An option after `--` belongs to the prompt.
    #[farhelm_testtrace::test]
    fn grok_requires_no_leader_before_the_option_boundary() {
        let admitted = vec![
            corridor_link(
                12,
                "/opt/test/bin/farhelm",
                &["farhelm", "internal", "hook", "--vendor", "grok"],
            ),
            corridor_link(
                11,
                "/bin/sh",
                &[
                    "sh",
                    "-c",
                    "/opt/test/bin/farhelm internal hook --vendor grok",
                ],
            ),
            corridor_link(
                10,
                "/opt/test/grok-1.0.92-linux-x86_64",
                &["grok", "--no-leader"],
            ),
        ];
        let attribution =
            grok_corridor(&admitted, false).expect("the versioned Grok image can report");
        assert_eq!(attribution.emitter.pid, 10);
        assert!(
            grok_corridor(&admitted, true).is_err(),
            "old emitter proof cannot authorize Grok Build"
        );

        for argv in [
            vec!["grok"],
            vec!["grok", "--", "--no-leader"],
            vec!["grok", "--no-leader=false"],
        ] {
            let chain = vec![
                corridor_link(
                    11,
                    "/opt/test/bin/farhelm",
                    &["farhelm", "internal", "hook", "--vendor", "grok"],
                ),
                corridor_link(10, "/opt/test/bin/grok", &argv),
            ];
            let refusal = grok_corridor(&chain, false)
                .expect_err("missing exact ownership evidence must refuse");
            assert!(refusal.contains("--no-leader"), "{refusal}");
        }
    }

    /// The first report can come from a nested process. Keep each ancestor
    /// through the terminal root so the parent can later correct that choice.
    #[farhelm_testtrace::test]
    fn grok_attributes_the_nested_reporter_and_keeps_its_ancestors() {
        let nested = vec![
            corridor_link(
                13,
                "/opt/test/bin/farhelm",
                &["farhelm", "internal", "hook", "--vendor", "grok"],
            ),
            corridor_link(12, "/opt/test/child-grok", &["grok", "--no-leader"]),
            corridor_link(
                11,
                "/opt/test/grok-1.0.92-linux-x86_64",
                &["grok", "--no-leader"],
            ),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let attribution =
            grok_corridor(&nested, false).expect("the first non-trampoline ran the hook");
        assert_eq!(attribution.emitter.pid, 12);
        let ancestors: Vec<_> = attribution
            .ancestors
            .iter()
            .map(|process| process.pid)
            .collect();
        assert_eq!(ancestors, [11, 10]);
    }

    /// The backend check belongs to the process that ran this hook. A flag
    /// farther up the chain cannot authorize a report with missing emitter evidence.
    #[farhelm_testtrace::test]
    fn grok_requires_the_emitters_own_backend_evidence() {
        let reporter = || {
            corridor_link(
                13,
                "/opt/test/bin/farhelm",
                &["farhelm", "internal", "hook", "--vendor", "grok"],
            )
        };
        let parent = || corridor_link(11, "/opt/test/bin/grok", &["grok", "--no-leader"]);
        let unowned = corridor_link(12, "/opt/test/grok-child", &["grok"]);
        let missing = corridor_link_no_argv(12, "/opt/test/grok-child");
        let refusal = grok_corridor(&[reporter(), unowned, parent()], false)
            .expect_err("an ancestor's option cannot stand in for the emitter's");
        assert!(refusal.contains("--no-leader"), "{refusal}");
        let refusal = grok_corridor(&[reporter(), missing, parent()], false)
            .expect_err("the emitter's unavailable argv must refuse");
        assert!(refusal.contains("command line is unavailable"), "{refusal}");
    }

    /// The private backend on Grok Build 2.0.15, below a resident wrapper.
    /// The shell carries Node's arguments too, so a search up the ancestry
    /// could easily turn missing evidence into an apparent match.
    fn grok_build_chain() -> Vec<ChainLink> {
        let backend = [
            "node",
            "--listen",
            "unix:///data/grok/agent-host/daemon-12.sock",
            "--stop-on-stdin-close",
            "--local-loop",
            "--grok-host-server",
            "server",
            "--grok-client-hooks",
        ];
        let mut shell = vec!["sh", "-c", "script", "grok-agent-host-supervisor"];
        shell.extend(backend);
        vec![
            corridor_link(
                16,
                "/opt/bin/farhelm",
                &["farhelm", "internal", "hook", "--vendor", "grok"],
            ),
            corridor_link(
                15,
                "/bin/sh",
                &["sh", "-c", "farhelm internal hook --vendor grok"],
            ),
            corridor_link(14, "/opt/bin/node", &backend),
            corridor_link(13, "/bin/dash", &shell),
            corridor_link(
                12,
                "/opt/agent-host-2.0.15-linux-x86_64",
                &["/opt/bin/grok", "--no-leader", "--", "--leader"],
            ),
            corridor_link(11, "/opt/wrapper", &["wrapper", "--no-leader"]),
            corridor_link(10, "/bin/bash", &["bash"]),
        ]
    }

    /// The socket ties the reporting backend to its launcher. Shared mode
    /// uses the same Node flags, and a nested Grok can have its own socket.
    /// Keep the backend itself as the pin so an outer backend can correct it.
    #[farhelm_testtrace::test]
    fn grok_build_binds_the_backend_socket_to_the_invoking_cli() {
        let chain = grok_build_chain();
        let attribution = grok_corridor(&chain, true).expect("private Grok Build backend");
        assert_eq!(attribution.emitter.pid, 14);
        assert_eq!(
            attribution
                .ancestors
                .iter()
                .map(|p| p.pid)
                .collect::<Vec<_>>(),
            [13, 12, 11, 10]
        );
        assert!(
            grok_corridor(&chain, false).is_err(),
            "a delayed old report needs --no-leader on the emitter"
        );
        for socket in [
            "unix:///data/grok/leader.sock.daemon",
            "unix:///data/grok/agent-host/daemon-11.sock",
            "unix:///data/grok/agent-host/daemon-13.sock",
            "unix:///data/grok/agent-host/daemon-112.sock",
            "unix:///data/grok/other/daemon-12.sock",
            "unix://relative/agent-host/daemon-12.sock",
            "/data/grok/agent-host/daemon-12.sock",
        ] {
            let mut wrong = chain.clone();
            wrong[2].argv.as_mut().unwrap()[2] = socket.as_bytes().to_vec();
            assert!(grok_corridor(&wrong, true).is_err(), "{socket}");
        }
        for extra in [
            vec!["--listen", "unix:///shared.daemon"],
            vec!["--listen=unix:///shared.daemon"],
        ] {
            let mut ambiguous = chain.clone();
            ambiguous[2]
                .argv
                .as_mut()
                .unwrap()
                .extend(extra.iter().map(|s| s.as_bytes().to_vec()));
            assert!(grok_corridor(&ambiguous, true).is_err(), "{extra:?}");
        }
    }

    /// Only the immediate Grok invocation and Node emitter can establish
    /// ownership. The wrapper and shell still carry the missing arguments
    /// in these cases, and the prompt can spell an option verbatim.
    #[farhelm_testtrace::test]
    fn grok_build_requires_both_option_sets_on_their_own_processes() {
        let chain = grok_build_chain();
        grok_corridor(&chain, true).expect("the unmodified chain qualifies");
        for index in 2..=4 {
            let mut missing = chain.clone();
            missing[index].argv = None;
            assert!(
                grok_corridor(&missing, true).is_err(),
                "missing argv at {index}"
            );
        }
        let mut wrong_shell = chain.clone();
        wrong_shell[3].argv.as_mut().unwrap()[3] = b"wrapper".to_vec();
        assert!(grok_corridor(&wrong_shell, true).is_err());
        for argv in [
            vec!["grok"],
            vec!["grok", "--", "--no-leader"],
            vec!["grok", "--no-leader=false"],
            vec!["grok", "--no-leader", "--leader"],
            vec!["wrapper", "--no-leader"],
        ] {
            let mut wrong = chain.clone();
            wrong[4] = corridor_link(12, "/opt/grok", &argv);
            assert!(grok_corridor(&wrong, true).is_err(), "{argv:?}");
        }
        // Losing any one backend argument, or moving it into the prompt,
        // leaves no complete proof even though the launcher is unchanged.
        for index in 0..chain[2].argv.as_ref().unwrap().len() {
            let mut wrong = chain.clone();
            let argv = wrong[2].argv.as_mut().unwrap();
            let argument = argv.remove(index);
            assert!(
                grok_corridor(&wrong, true).is_err(),
                "missing backend argument {index}"
            );
            wrong[2]
                .argv
                .as_mut()
                .unwrap()
                .extend([b"--".to_vec(), argument]);
            assert!(
                grok_corridor(&wrong, true).is_err(),
                "backend argument {index} past --"
            );
        }
    }

    /// The installed hook command for OMP reports, as the kernel captures
    /// it on the reporter.
    fn omp_hook_argv() -> Vec<&'static str> {
        vec![
            "/opt/test/bin/farhelm",
            "internal",
            "hook",
            "--vendor",
            "omp",
        ]
    }

    /// The installed-shape runtime link: the Bun image running the bundle
    /// entry at the observed install path, with TUI argv behind it.
    fn omp_runtime_link(pid: u32, tail: &[&str]) -> ChainLink {
        let mut argv = vec![
            "bun",
            "/opt/omp/node_modules/@oh-my-pi/pi-coding-agent/dist/cli.js",
        ];
        argv.extend(tail.iter().copied());
        corridor_link(pid, "/opt/bun/bin/bun", &argv)
    }

    /// The installed `omp` launch admits a direct hook child of the
    /// Bun-executed bundle: interpreter plus canonical entry plus TUI
    /// grammar, with the root anchor accepted by position.
    ///
    /// Why this test matters: it is the primary supported shape — the one
    /// production launches take — so the corridor must keep admitting it
    /// while every refusal below stays closed.
    #[farhelm_testtrace::test]
    fn an_installed_omp_runtime_with_a_direct_hook_child_is_admitted() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(11, &[]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect("the installed shape must be admitted");
        assert_eq!(emitter.pid, 11, "the emitter is the Bun runtime");
    }

    /// The root anchor may itself be the runtime: a root process that exec'd into
    /// the launch has no wrapper link left, and position must not cost it
    /// the emitter role.
    #[farhelm_testtrace::test]
    fn a_root_execd_into_the_runtime_is_still_the_emitter() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(11, &["--resume", "conv.jsonl"]),
        ];
        let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect("an exec'd root runtime must be admitted");
        assert_eq!(emitter.pid, 11);
    }

    /// The compiled target admits with the same TUI grammar: a native
    /// `omp` image whose argv stays interactive.
    #[farhelm_testtrace::test]
    fn a_compiled_omp_target_with_tui_argv_is_admitted() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            corridor_link(11, "/opt/test/bin/omp", &["omp", "--resume", "conv.jsonl"]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect("the compiled shape must be admitted");
        assert_eq!(emitter.pid, 11);
    }

    /// Two OMP runtimes refuse: a nested interactive child passes the
    /// asset gate on its own context, so only process attribution can
    /// refuse it — this is the central regression the corridor pins.
    #[farhelm_testtrace::test]
    fn a_nested_omp_runtime_is_refused() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            omp_runtime_link(11, &[]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("nested OMP must be refused");
        assert!(refusal.contains("nested OMP"), "{refusal}");
    }

    /// An unreadable interpreted terminal root must not hide an outer runtime
    /// above the reporting OMP. Direct runtime and readable package-launcher
    /// roots remain valid controls, so refusal cannot be explained by a broken
    /// emitter search or by refusing every Bun root.
    #[farhelm_testtrace::test]
    fn an_omp_launch_refuses_an_unreadable_runtime_root_above_the_emitter() {
        for root in [
            corridor_link_no_argv(11, "/opt/bun/bin/bun"),
            corridor_link_no_argv(11, "/opt/node/bin/node"),
        ] {
            let chain = vec![
                corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
                omp_runtime_link(12, &[]),
                root.clone(),
            ];
            let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
                .expect_err("a runtime root that is not the emitter must refuse");
            assert!(
                refusal.contains("not the reporting OMP runtime"),
                "{root:?}: {refusal}"
            );
        }

        let runtime_root = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
        ];
        let emitter = omp_corridor(
            &runtime_root,
            &crate::agent_kind::omp::OmpLaunchProgram::Omp,
        )
        .expect("a Bun root that is the reporting runtime stays admitted");
        assert_eq!(emitter.pid, 12);

        let launcher_root = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(
                11,
                "/opt/bun/bin/bun",
                &["bun", "x", "@oh-my-pi/pi-coding-agent"],
            ),
        ];
        let emitter = omp_corridor(
            &launcher_root,
            &crate::agent_kind::omp::OmpLaunchProgram::Bun,
        )
        .expect("a Bun launch's package launcher root stays admitted");
        assert_eq!(emitter.pid, 12);
    }

    /// Node-executed OMP refuses with its own diagnostic: execution and
    /// lifecycle parity for Node is unverified, so the shape fails closed
    /// rather than riding the `.js` suffix into the Bun rule.
    #[farhelm_testtrace::test]
    fn a_node_executed_omp_entry_is_refused() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            corridor_link(
                11,
                "/opt/node/bin/node",
                &[
                    "node",
                    "/opt/omp/node_modules/@oh-my-pi/pi-coding-agent/dist/cli.js",
                ],
            ),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("Node execution must be refused");
        assert!(refusal.contains("Node-executed OMP"), "{refusal}");
    }

    /// A direct Node launch program refuses before any link is examined:
    /// there is no descriptor in which it could be legitimate.
    #[farhelm_testtrace::test]
    fn a_node_launch_program_is_refused_upfront() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(11, &[]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Node)
            .expect_err("a Node launch program must be refused");
        assert!(refusal.contains("Node-executed OMP"), "{refusal}");
    }

    /// An unknown launch program refuses: the live chain must agree with
    /// how the session was launched, not merely look like some OMP shape.
    #[farhelm_testtrace::test]
    fn an_unknown_launch_program_is_refused() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(11, &[]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Unknown)
            .expect_err("an unknown launch program must be refused");
        assert!(refusal.contains("not a supported runtime"), "{refusal}");
    }

    /// A same-named entry elsewhere is not the selected bundle: suffix
    /// matching keeps a decoy `dist/cli.js` out of the descriptor.
    #[farhelm_testtrace::test]
    fn a_same_named_entry_outside_the_bundle_is_refused() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            corridor_link(11, "/opt/bun/bin/bun", &["bun", "/tmp/dist/cli.js"]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("a decoy entry must be refused");
        assert!(refusal.contains("no attributable OMP runtime"), "{refusal}");
    }

    /// A Bun runtime without readable argv is missing evidence, not an
    /// emitter: the descriptor binds interpreter AND entry point, and an
    /// entry point that cannot be read cannot be bound.
    #[farhelm_testtrace::test]
    fn a_bun_runtime_without_readable_argv_is_refused() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            corridor_link_no_argv(11, "/opt/bun/bin/bun"),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("an argv-less Bun link must be refused");
        assert!(refusal.contains("no attributable OMP runtime"), "{refusal}");
    }

    /// The live runtime argv must still describe an interactive
    /// conversation: a process that exec'd from a TUI launch into `--print`
    /// is no longer the interactive runtime, even though its launch was.
    #[farhelm_testtrace::test]
    fn a_runtime_execd_into_print_shape_is_refused() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(11, &["-p", "summarize this"]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("a print-shaped runtime must be refused");
        assert!(
            refusal.contains("no longer describes an interactive conversation"),
            "{refusal}"
        );
    }

    /// A composed initial prompt stays opaque to live-report admission even
    /// when it resembles an exiting option, utility command or file reference.
    /// Hook injection still refuses a preexisting delimiter: appending hooks
    /// there would make them message text, unlike this already-composed runtime.
    #[farhelm_testtrace::test]
    fn initial_prompt_omp_runtime_keeps_conversation_report_admission() {
        for text in [
            "--print",
            "--mode rpc",
            "models",
            "@notes.txt",
            "first\nsecond",
        ] {
            let mut args = vec!["-e".to_string(), "/fixture/reporter.ts".into()];
            args.extend(
                farhelm_proto::LaunchHarness::Omp
                    .initial_prompt_arguments(text)
                    .unwrap(),
            );
            let words: Vec<_> = args.iter().map(String::as_str).collect();
            let chain = vec![
                corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
                omp_runtime_link(11, &words),
                corridor_link(10, "/bin/bash", &["-bash"]),
            ];
            let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
                .expect("a literal first message must not disable conversation capture");
            assert_eq!(emitter.pid, 11);
            let mut invocation = vec!["omp".to_string()];
            invocation.extend(args);
            assert!(matches!(
                crate::agent_kind::omp::omp_injection_decision(&invocation),
                crate::agent_kind::omp::OmpInjection::Leave(_)
            ));
        }
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(11, &["--print", "--", "literal message"]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("a real print option before the message still refuses");
        assert!(
            refusal.contains("no longer describes an interactive conversation"),
            "{refusal}"
        );
    }

    /// A utility subcommand in the live runtime argv refuses the same way:
    /// the grammar is the launch classifier's, re-read live.
    #[farhelm_testtrace::test]
    fn a_runtime_execd_into_a_utility_command_is_refused() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(11, &["models"]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("a utility-shaped runtime must be refused");
        assert!(
            refusal.contains("no longer describes an interactive conversation"),
            "{refusal}"
        );
    }

    /// A hook trampoline between reporter and runtime admits: the vendor
    /// runs hook commands through a shell, and the corridor must not
    /// refuse production's own shape.
    #[farhelm_testtrace::test]
    fn a_hook_trampoline_below_an_omp_runtime_is_admitted() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            corridor_link(
                12,
                "/bin/sh",
                &["sh", "-c", "farhelm internal hook --vendor omp"],
            ),
            omp_runtime_link(11, &[]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect("a hook trampoline must be admitted");
        assert_eq!(emitter.pid, 11);
    }

    /// An interactive shell between reporter and runtime refuses: only the
    /// narrow hook trampoline may sit below the runtime.
    #[farhelm_testtrace::test]
    fn an_interactive_shell_below_an_omp_runtime_is_refused() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            corridor_link(12, "/bin/bash", &["bash"]),
            omp_runtime_link(11, &[]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("an interactive shell must be refused");
        assert!(refusal.contains("unclassified intermediary"), "{refusal}");
    }

    /// A mixed-harness intermediary refuses with its own diagnostic: an
    /// outer OMP with a Pi descendant between runtime and reporter traveled
    /// through a different harness, even with inherited credentials.
    #[farhelm_testtrace::test]
    fn a_mixed_harness_intermediary_is_refused() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            corridor_link(12, "/opt/test/bin/pi", &["pi", "-p", "hi"]),
            omp_runtime_link(11, &[]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("a mixed-harness intermediary must be refused");
        assert!(
            refusal.contains("another session-hosting runtime"),
            "{refusal}"
        );
    }

    /// A `bun x` launcher above the runtime admits for a Bun launch: the
    /// package manager sits above the managed runtime, never below it.
    #[farhelm_testtrace::test]
    fn a_bun_package_launcher_above_the_runtime_is_admitted() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(
                11,
                "/opt/bun/bin/bun",
                &["bun", "x", "@oh-my-pi/pi-coding-agent"],
            ),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Bun)
            .expect("a bun package launcher must be admitted");
        assert_eq!(emitter.pid, 12);
    }

    /// Under a direct `bun <entry>` launch the terminal root is the session's
    /// own runtime, so a readable Bun root whose entry Farhelm cannot match
    /// must not let a recognised nested OMP below it report for the session.
    /// The same chain under a `bun x` launch keeps the root's positional
    /// exemption.
    #[farhelm_testtrace::test]
    fn a_direct_bun_launch_refuses_an_unmatched_bun_root_above_a_nested_omp() {
        use crate::agent_kind::omp::OmpLaunchProgram;
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(11, "/opt/bun/bin/bun", &["bun", "./vendor/omp/cli.js"]),
        ];
        let refusal = omp_corridor(&chain, &OmpLaunchProgram::BunEntry)
            .expect_err("a direct Bun launch's unmatched root must refuse");
        assert!(
            refusal.contains("not the reporting OMP runtime"),
            "{refusal}"
        );
        let emitter =
            omp_corridor(&chain, &OmpLaunchProgram::Bun).expect("bun x keeps its exemption");
        assert_eq!(emitter.pid, 12);
        // A supported direct launch, whose root is the recognised runtime, still admits.
        let direct = [chain[0].clone(), omp_runtime_link(11, &[])];
        let emitter = omp_corridor(&direct, &OmpLaunchProgram::BunEntry).expect("direct launch");
        assert_eq!(emitter.pid, 11);
    }

    /// A launcher selecting another package refuses: the exact package
    /// selection is what makes a launcher this launch's, and an unrelated
    /// package above the runtime contradicts it.
    #[farhelm_testtrace::test]
    fn a_bun_launcher_for_another_package_is_refused() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(11, "/opt/bun/bin/bun", &["bun", "x", "some-other-tool"]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Bun)
            .expect_err("a foreign package launcher must be refused");
        assert!(refusal.contains("unclassified intermediary"), "{refusal}");
    }

    /// A launcher between runtime and root anchor contradicts an
    /// installed-`omp` launch: the installed command runs its runtime
    /// directly under the terminal root, so a package manager in between is
    /// not this launch's shape. (The root anchor is otherwise accepted by
    /// position, apart from an unreadable Bun or Node root above the emitter;
    /// this test keeps a shell anchor above the launcher to pin the
    /// middle-link rule rather than the anchor rule.)
    #[farhelm_testtrace::test]
    fn a_launcher_above_an_installed_omp_launch_is_refused() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(
                11,
                "/opt/bun/bin/bun",
                &["bun", "x", "@oh-my-pi/pi-coding-agent"],
            ),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("a launcher above an installed launch must be refused");
        assert!(refusal.contains("unclassified intermediary"), "{refusal}");
    }

    /// An npm launcher selecting OMP's exact package admits for an npm
    /// launch, with the Bun-resulting runtime below it carrying the proof.
    #[farhelm_testtrace::test]
    fn an_npm_launcher_with_exact_package_selection_is_admitted() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(
                11,
                "/opt/node/bin/node",
                &[
                    "node",
                    "/opt/node/lib/node_modules/npm/bin/npm-cli.js",
                    "exec",
                    "--package=@oh-my-pi/pi-coding-agent",
                    "--",
                    "omp",
                ],
            ),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Npm)
            .expect("an exact npm selection must be admitted");
        assert_eq!(emitter.pid, 12);
    }

    /// A missing terminal-root command line must not turn a nested OMP into
    /// the session's Resume target, even for a custom Bun or npm launch.
    ///
    /// The chain contains one recognizable runtime below an interpreted root
    /// process whose arguments are unavailable, as when they exceed the read
    /// budget. Refusal at the root boundary distinguishes this from the
    /// ordinary no-runtime and unclassified-middle-link refusals.
    #[farhelm_testtrace::test]
    fn every_omp_launch_refuses_an_unreadable_runtime_root() {
        use crate::agent_kind::omp::OmpLaunchProgram;
        for program in [
            OmpLaunchProgram::Omp,
            OmpLaunchProgram::Bun,
            OmpLaunchProgram::BunEntry,
            OmpLaunchProgram::Npm,
        ] {
            for image in ["/opt/bun/bin/bun", "/opt/node/bin/node"] {
                let chain = vec![
                    corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
                    omp_runtime_link(12, &[]),
                    corridor_link_no_argv(11, image),
                ];
                let refusal = omp_corridor(&chain, &program)
                    .expect_err("an unreadable interpreted root cannot exclude an outer runtime");
                assert!(
                    refusal.contains("not the reporting OMP runtime"),
                    "{program:?}, {image}: {refusal}"
                );
            }
        }
    }

    /// npm rewrites its command line into a process title, so under a Bun
    /// or npm launch a readable terminal root need not retain an exact
    /// launcher shape; the emitter must still be the recognized OMP below
    /// that root. An installed `omp` launch and a direct `bun <entry>` launch
    /// are the exceptions: no launcher sits at their root, so a readable Bun
    /// or Node root that is not the emitter still refuses there.
    #[farhelm_testtrace::test]
    fn package_launches_admit_a_readable_non_emitter_root() {
        use crate::agent_kind::omp::OmpLaunchProgram;
        for program in [
            OmpLaunchProgram::Omp,
            OmpLaunchProgram::Bun,
            OmpLaunchProgram::BunEntry,
            OmpLaunchProgram::Npm,
        ] {
            for root in [
                corridor_link(11, "/opt/node/bin/node", &["npm exec omp"]),
                corridor_link(11, "/opt/bun/bin/bun", &["bun", "/opt/other/tool.js"]),
            ] {
                assert!(root.argv.is_some(), "the root's arguments must be readable");
                let chain = vec![
                    corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
                    omp_runtime_link(12, &[]),
                    root,
                ];
                let result = omp_corridor(&chain, &program);
                if matches!(program, OmpLaunchProgram::Omp | OmpLaunchProgram::BunEntry) {
                    let refusal =
                        result.expect_err("installed omp refuses a non-emitter runtime root");
                    assert!(
                        refusal.contains("not the reporting OMP runtime"),
                        "{program:?}: {refusal}"
                    );
                } else {
                    let emitter =
                        result.expect("readable root arguments need no package-launcher match");
                    assert_eq!(emitter.pid, 12, "{program:?}: the root is not the emitter");
                }
            }
        }
    }

    /// An npm command string refuses even with an otherwise valid OMP
    /// package selection, boundary, and command: `-c` runs its string
    /// as a script instead of the selected bin. The selection is valid
    /// on purpose — the admitted-selection test above accepts this
    /// chain minus the `-c`, so the refusal isolates the command
    /// string rather than a missing selection.
    #[farhelm_testtrace::test]
    fn an_npm_command_string_is_refused() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(
                11,
                "/opt/node/bin/node",
                &[
                    "node",
                    "/opt/node/lib/node_modules/npm/bin/npm-cli.js",
                    "exec",
                    "--package=@oh-my-pi/pi-coding-agent",
                    "-c",
                    "omp --version",
                    "--",
                    "omp",
                ],
            ),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Npm)
            .expect_err("an npm command string must be refused");
        assert!(refusal.contains("unclassified intermediary"), "{refusal}");
    }

    /// The inline command-string spelling refuses too: `--call=...`
    /// is the same script mode as `-c`, and the valid selection,
    /// boundary, and command around it isolate the spelling as the
    /// reason, the way the `-c` test above does.
    #[farhelm_testtrace::test]
    fn an_npm_inline_command_string_is_refused() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(
                11,
                "/opt/node/bin/node",
                &[
                    "node",
                    "/opt/node/lib/node_modules/npm/bin/npm-cli.js",
                    "exec",
                    "--package=@oh-my-pi/pi-coding-agent",
                    "--call=omp --version",
                    "--",
                    "omp",
                ],
            ),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Npm)
            .expect_err("an inline npm command string must be refused");
        assert!(refusal.contains("unclassified intermediary"), "{refusal}");
    }

    /// A foreign command after the boundary refuses: the package being
    /// available is not the bin being selected. Paired with the
    /// admitted-selection test, which differs only in the command
    /// token, so the refusal isolates the selection.
    #[farhelm_testtrace::test]
    fn a_foreign_command_after_the_npm_boundary_is_refused() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(
                11,
                "/opt/node/bin/node",
                &[
                    "node",
                    "/opt/node/lib/node_modules/npm/bin/npm-cli.js",
                    "exec",
                    "--package=@oh-my-pi/pi-coding-agent",
                    "--",
                    "some-other-command",
                ],
            ),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Npm)
            .expect_err("a foreign command after the boundary must be refused");
        assert!(refusal.contains("unclassified intermediary"), "{refusal}");
    }

    /// npx's bare positional package form admits: the first token names
    /// OMP's package and npx runs its bin, with the Bun-resulting
    /// runtime below carrying the proof as in the npm case.
    #[farhelm_testtrace::test]
    fn an_npx_positional_package_is_admitted() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(
                11,
                "/opt/node/bin/node",
                &[
                    "node",
                    "/opt/node/lib/node_modules/npm/bin/npx-cli.js",
                    "@oh-my-pi/pi-coding-agent",
                ],
            ),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Npm)
            .expect("a positional npx package selection must be admitted");
        assert_eq!(emitter.pid, 12);
    }

    /// npx's option form admits with the same option grammar as npm's:
    /// exact `--package` selectors in mixed joined and separated
    /// spellings, repeats allowed, then the `--` boundary and OMP's
    /// bin. This pins the third accepted form and the selector
    /// multiplicity the grammar documents — the `selected` flag the
    /// refusal test below checks is what these repeats set.
    #[farhelm_testtrace::test]
    fn an_npx_option_form_with_repeated_selectors_is_admitted() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(
                11,
                "/opt/node/bin/node",
                &[
                    "node",
                    "/opt/node/lib/node_modules/npm/bin/npx-cli.js",
                    "--package=@oh-my-pi/pi-coding-agent",
                    "--package",
                    "@oh-my-pi/pi-coding-agent",
                    "--",
                    "omp",
                ],
            ),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Npm)
            .expect("an npx option-form selection must be admitted");
        assert_eq!(emitter.pid, 12);
    }

    /// A boundary with no package selector refuses: the option grammar
    /// requires at least one exact selector, so a bare `-- omp` names
    /// no package to run the bin from. The admitted option-form test
    /// above differs only in carrying selectors, isolating the
    /// lower bound of the documented multiplicity.
    #[farhelm_testtrace::test]
    fn an_npm_boundary_without_a_package_selection_is_refused() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(
                11,
                "/opt/node/bin/node",
                &[
                    "node",
                    "/opt/node/lib/node_modules/npm/bin/npm-cli.js",
                    "exec",
                    "--",
                    "omp",
                ],
            ),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Npm)
            .expect_err("a selector-less boundary must be refused");
        assert!(refusal.contains("unclassified intermediary"), "{refusal}");
    }

    /// A transparent shell trampoline exec'ing the launch's runtime admits:
    /// the wrapper disappears into the runtime it names.
    #[farhelm_testtrace::test]
    fn a_shell_trampoline_execing_the_runtime_is_admitted() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(11, "/bin/sh", &["sh", "-c", "exec omp --resume conv.jsonl"]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect("a transparent trampoline must be admitted");
        assert_eq!(emitter.pid, 12);
    }

    /// A shell trampoline exec'ing another program is not this launch's
    /// transparency: the target must name the launch's own runtime.
    #[farhelm_testtrace::test]
    fn a_shell_trampoline_execing_another_program_is_refused() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(11, "/bin/sh", &["sh", "-c", "exec some-wrapper"]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("a foreign trampoline target must be refused");
        assert!(refusal.contains("unclassified intermediary"), "{refusal}");
    }

    /// A chained trampoline command mentions the runtime without being
    /// only the runtime: substring presence must not pass.
    #[farhelm_testtrace::test]
    fn a_chained_trampoline_mentioning_the_runtime_is_refused() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &omp_hook_argv()),
            omp_runtime_link(12, &[]),
            corridor_link(11, "/bin/sh", &["sh", "-c", "echo ready; exec omp"]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("a chained trampoline must be refused");
        assert!(refusal.contains("unclassified intermediary"), "{refusal}");
    }

    /// An entry spelling through a symlink resolves to the bundle: the
    /// installed `omp` command is a symlink, and the kernel hands Bun
    /// the launched spelling rather than the resolved bundle path —
    /// observed live as `bun <home>/.bun/bin/omp ...`, which the
    /// raw suffix alone would refuse. A dangling spelling resolves to
    /// nothing and refuses through the raw fallback.
    ///
    /// Why this test matters: without resolution, every production
    /// launch fails the descriptor while synthetic direct-entry chains
    /// pass — the suite would prove a shape production never takes.
    #[farhelm_testtrace::test]
    fn an_entry_spelling_through_a_symlink_resolves_to_the_bundle() {
        let scratch = farhelm_teststate::tempdir().expect("fixture directory");
        let entry = scratch
            .path()
            .join("node_modules/@oh-my-pi/pi-coding-agent/dist/cli.js");
        std::fs::create_dir_all(entry.parent().expect("bundle parent")).expect("bundle layout");
        std::fs::write(&entry, b"fixture entry").expect("entry file");
        let shim = scratch.path().join("omp-shim");
        std::os::unix::fs::symlink(&entry, &shim).expect("entry symlink");
        let resolved = resolved_omp_entry(None, &os_bytes(&shim)).expect("the shim resolves");
        assert!(
            is_omp_bundle_entry(&resolved),
            "the canonical path names the bundle: {resolved:?}"
        );
        assert!(
            resolved_omp_entry(None, b"/nonexistent-omp-entry-xyz").is_none(),
            "a dangling spelling resolves to nothing"
        );
        let shim_arg = shim.to_str().expect("UTF-8 fixture path").to_owned();
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &omp_hook_argv()),
            corridor_link(11, "/opt/bun/bin/bun", &["bun", shim_arg.as_str()]),
            corridor_link(10, "/bin/bash", &["-bash"]),
        ];
        let emitter = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect("the symlinked entry admits");
        assert_eq!(emitter.pid, 11);
    }

    /// A non-hook reporter refuses even with a clean chain behind it: the
    /// corridor never admits on ancestry shape alone.
    #[farhelm_testtrace::test]
    fn an_omp_reporter_without_hook_shape_is_refused() {
        let chain = vec![
            corridor_link(
                12,
                "/opt/test/bin/farhelm",
                &["farhelm", "agent", "instructions"],
            ),
            omp_runtime_link(11, &[]),
        ];
        let refusal = omp_corridor(&chain, &crate::agent_kind::omp::OmpLaunchProgram::Omp)
            .expect_err("a non-hook reporter must be refused");
        assert!(refusal.contains("supported hook invocation"), "{refusal}");
    }

    // Claude's positional corridor. The images below are spelled the way
    // the native installer lays Claude out (a version-named executable) on
    // purpose: the corridor must decide by position alone, so a test that
    // happened to use a `claude`-named image could not tell a positional
    // rule from an image rule.

    /// The hook command the Claude injection installs, as the kernel
    /// captures it on the reporter.
    fn claude_hook_argv() -> Vec<&'static str> {
        vec![
            "/opt/test/bin/farhelm",
            "internal",
            "hook",
            "--vendor",
            "claude",
            "--announce",
        ]
    }

    /// The `sh -c` link Claude Code puts between itself and a hook command.
    fn claude_hook_trampoline(pid: u32) -> ChainLink {
        corridor_link(
            pid,
            "/usr/bin/dash",
            &[
                "/bin/sh",
                "-c",
                "'/opt/test/bin/farhelm' internal hook --vendor claude --announce",
            ],
        )
    }

    const CLAUDE_IMAGE: &str = "/home/user/.local/share/claude/versions/2.1.284";

    /// Muse's versioned image and resident launch wrappers carry no identity
    /// rule. Its reporter spelling still enters the same positional corridor,
    /// retaining every ancestor that could later correct child-first capture.
    #[farhelm_testtrace::test]
    fn muse_admits_its_hook_below_resident_wrappers_without_image_identification() {
        let chain = vec![
            corridor_link(
                14,
                "/opt/test/bin/farhelm",
                &["farhelm", "internal", "hook", "--vendor", "muse"],
            ),
            corridor_link(
                13,
                "/bin/dash",
                &["sh", "-c", "farhelm internal hook --vendor muse"],
            ),
            corridor_link(12, "/opt/vendor/muse-bin-1.4.14", &["anything-at-all"]),
            corridor_link(11, "/opt/test/wrapper", &["resident-wrapper"]),
            corridor_link(10, "/opt/test/outer", &["outer-wrapper"]),
        ];
        let attributed = positional_corridor(&chain, PositionalReporter::BuiltIn)
            .expect("Muse callback reaches its emitter");
        assert_eq!(attributed.emitter, claude_identity(12));
        assert_eq!(
            attributed.ancestors,
            vec![claude_identity(11), claude_identity(10)]
        );
    }

    /// Keep expected identities explicit about PID reuse without repeating
    /// the deterministic start-token convention of `corridor_link` in each test.
    fn claude_identity(pid: u32) -> ProcessIdentity {
        ProcessIdentity {
            pid,
            start: u64::from(pid) * 1000,
        }
    }

    /// A short-lived hook shell may survive or exec the reporter. Only the documented positional
    /// trampoline gets skipped, so a child session's own script remains its own emitter.
    #[farhelm_testtrace::test]
    fn custom_reporter_uses_only_its_documented_positional_trampoline() {
        const CONTRACT: &str =
            "website/src/content/docs/docs/agents/custom-agent-contract.md, Contract changelog";
        let reporter = || {
            corridor_link(
                12,
                "/opt/test/bin/farhelm",
                &[
                    "farhelm",
                    "custom-agent",
                    "report-conversation",
                    "--id",
                    "conv-123",
                ],
            )
        };
        let source = || corridor_link(10, "/opt/test/custom", &["acme-code"]);
        let direct = vec![reporter(), source()];
        let from = |chain: &[ChainLink]| {
            positional_corridor(chain, PositionalReporter::Custom)
                .expect(CONTRACT)
                .emitter
        };
        assert_eq!(from(&direct), claude_identity(10), "{CONTRACT}");
        assert!(
            positional_corridor(&direct, PositionalReporter::BuiltIn).is_err(),
            "{CONTRACT}"
        );

        for (script, emitter) in [
            (r#"farhelm custom-agent report-conversation --id "$1""#, 10),
            (
                r#"farhelm custom-agent report-conversation --id "$1"; :"#,
                11,
            ),
            (
                r#"farhelm custom-agent report-conversation --id "$1" | cat"#,
                11,
            ),
        ] {
            let trampoline = corridor_link(11, "/bin/sh", &["sh", "-c", script, "_", "conv-123"]);
            let chain = vec![reporter(), trampoline, source()];
            assert_eq!(
                from(&chain),
                claude_identity(emitter),
                "{CONTRACT}: {script}"
            );
        }
    }

    /// A plain launch as observed on Claude Code 2.1.284: the terminal root
    /// process
    /// IS Claude, which runs the hook through a non-exec'ing `sh -c`.
    ///
    /// Why this test matters: this is the shape every ordinary Claude
    /// session reports through, so refusing it would silently cost every
    /// session its hook-reported identity and leave Restart unavailable.
    #[farhelm_testtrace::test]
    fn claude_admits_a_hook_run_by_the_root_process_through_a_trampoline() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &claude_hook_argv()),
            claude_hook_trampoline(11),
            corridor_link(10, CLAUDE_IMAGE, &["claude"]),
        ];
        let attribution = claude_corridor(&chain).expect("the foreground's hook must attribute");
        assert_eq!(attribution.emitter, claude_identity(10));
        assert!(attribution.ancestors.is_empty());
    }

    /// The same launch when the hook's shell `exec`s the hook (bash does;
    /// dash on some versions does too): no trampoline link survives.
    ///
    /// Why this test matters: the emitter's position must not depend on
    /// which `/bin/sh` the host ships.
    #[farhelm_testtrace::test]
    fn claude_admits_a_hook_whose_shell_execd_it() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &claude_hook_argv()),
            corridor_link(10, CLAUDE_IMAGE, &["claude"]),
        ];
        let attribution = claude_corridor(&chain).expect("an exec'd hook must attribute");
        assert_eq!(attribution.emitter, claude_identity(10));
        assert!(attribution.ancestors.is_empty());
    }

    /// A supported one-level wrapper launch: a resident wrapper is the
    /// terminal root process and Claude is its direct child. The wrapper's image
    /// and argv are irrelevant.
    ///
    /// Why this test matters: wrapper launches are a supported launch
    /// shape (`e2e/wrapper_launch.rs`), and they must keep hook capture.
    #[farhelm_testtrace::test]
    fn claude_admits_a_hook_under_a_one_level_wrapper() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &claude_hook_argv()),
            claude_hook_trampoline(12),
            corridor_link(11, CLAUDE_IMAGE, &["claude"]),
            corridor_link(10, "/opt/test/bin/wrapper", &["wrapper", "run", "/work"]),
        ];
        let attribution = claude_corridor(&chain).expect("a one-level wrapper must attribute");
        assert_eq!(attribution.emitter, claude_identity(11));
        assert_eq!(attribution.ancestors, vec![claude_identity(10)]);
    }

    /// A shelled-out sub-agent: the foreground Claude (the terminal root) runs a
    /// shell for its Bash tool, the shell runs a second `claude`, and that
    /// child runs a reporting hook it picked up from settings.
    ///
    /// The corridor must identify the child and retain both its shell and
    /// foreground parent. Admission uses those identities to refuse a rival
    /// of the pinned parent or correct a child-first pin when the parent reports.
    #[farhelm_testtrace::test]
    fn claude_attributes_a_shelled_out_child_and_every_ancestor() {
        let chain = vec![
            corridor_link(14, "/opt/test/bin/farhelm", &claude_hook_argv()),
            claude_hook_trampoline(13),
            corridor_link(12, CLAUDE_IMAGE, &["claude", "-p", "do the thing"]),
            corridor_link(
                11,
                "/bin/bash",
                &[
                    "/bin/bash",
                    "-c",
                    "-l",
                    "eval 'claude -p \"do the thing\"' && pwd -P",
                ],
            ),
            corridor_link(10, CLAUDE_IMAGE, &["claude"]),
        ];
        let attribution = claude_corridor(&chain).expect("the child must attribute");
        assert_eq!(attribution.emitter, claude_identity(12));
        assert_eq!(
            attribution.ancestors,
            vec![claude_identity(11), claude_identity(10)]
        );
    }

    /// An exec'd hook shell does not change which child emitted the report.
    /// Skipping trampolines must never move past the first real process, or
    /// admission could mistake a nested child for its pinned foreground parent.
    #[farhelm_testtrace::test]
    fn claude_attributes_a_shelled_out_child_whose_hook_shell_execd() {
        let chain = vec![
            corridor_link(13, "/opt/test/bin/farhelm", &claude_hook_argv()),
            corridor_link(12, CLAUDE_IMAGE, &["claude", "-p", "x"]),
            corridor_link(
                11,
                "/bin/bash",
                &["/bin/bash", "-c", "-l", "claude -p x; true"],
            ),
            corridor_link(10, CLAUDE_IMAGE, &["claude"]),
        ];
        let attribution = claude_corridor(&chain).expect("the child must attribute");
        assert_eq!(attribution.emitter, claude_identity(12));
        assert_eq!(
            attribution.ancestors,
            vec![claude_identity(11), claude_identity(10)]
        );
    }

    /// Resident wrappers at multiple levels keep positional attribution.
    /// Every ancestor matters, including arbitrary non-Claude images: the
    /// first report pins the emitter without imposing an install-layout rule.
    #[farhelm_testtrace::test]
    fn claude_attributes_a_hook_under_a_two_level_wrapper() {
        let chain = vec![
            corridor_link(14, "/opt/test/bin/farhelm", &claude_hook_argv()),
            claude_hook_trampoline(13),
            corridor_link(12, CLAUDE_IMAGE, &["claude"]),
            corridor_link(11, "/bin/sh", &["sh", "/work/run-claude.sh"]),
            corridor_link(10, "/opt/test/bin/wrapper", &["wrapper", "run", "/work"]),
        ];
        let attribution = claude_corridor(&chain).expect("a two-level wrapper must attribute");
        assert_eq!(attribution.emitter, claude_identity(12));
        assert_eq!(
            attribution.ancestors,
            vec![claude_identity(11), claude_identity(10)]
        );
    }

    /// The owned terminal root is the end of the chain even if its argv has
    /// hook-shell shape. Skipping it would turn a valid direct launch into no
    /// emitter.
    #[farhelm_testtrace::test]
    fn claude_stops_skipping_trampolines_at_the_root_anchor() {
        let chain = vec![
            corridor_link(12, "/opt/test/bin/farhelm", &claude_hook_argv()),
            claude_hook_trampoline(11),
            claude_hook_trampoline(10),
        ];
        let attribution = claude_corridor(&chain).expect("the root must remain the emitter");
        assert_eq!(attribution.emitter, claude_identity(10));
        assert!(attribution.ancestors.is_empty());
    }

    /// A shell doing more than invoking the hook is a real emitter, not a
    /// trampoline. Retain all higher links, even ones that resemble hook shells;
    /// only the consecutive trampoline prefix immediately above the reporter skips.
    #[farhelm_testtrace::test]
    fn claude_keeps_nontrampoline_shells_and_trampoline_shaped_ancestors() {
        let chain = vec![
            corridor_link(14, "/opt/test/bin/farhelm", &claude_hook_argv()),
            claude_hook_trampoline(13),
            corridor_link(
                12,
                "/bin/sh",
                &["sh", "-c", "farhelm internal hook --vendor claude; true"],
            ),
            claude_hook_trampoline(11),
            corridor_link_no_argv(10, "/opt/test/bin/resident-wrapper"),
        ];
        let attribution = claude_corridor(&chain).expect("the nontrampoline shell must attribute");
        assert_eq!(attribution.emitter, claude_identity(12));
        assert_eq!(
            attribution.ancestors,
            vec![claude_identity(11), claude_identity(10)]
        );
    }

    /// A process that is not the hook invocation refuses however clean the
    /// chain above it is, and so does a chain holding only the reporter.
    ///
    /// Why this test matters: position proves which process ran the
    /// reporter, which only means something when the reporter is the hook.
    #[farhelm_testtrace::test]
    fn claude_refuses_a_non_hook_reporter_and_a_reporter_that_is_the_root() {
        let refusal = claude_corridor(&[]).expect_err("empty ancestry has no reporter");
        assert!(refusal.contains("ancestry is empty"), "{refusal}");
        let not_hook = vec![
            corridor_link(
                11,
                "/opt/test/bin/farhelm",
                &["farhelm", "agent", "instructions"],
            ),
            corridor_link(10, CLAUDE_IMAGE, &["claude"]),
        ];
        let refusal = claude_corridor(&not_hook).expect_err("a non-hook reporter must refuse");
        assert!(refusal.contains("supported hook invocation"), "{refusal}");

        let no_argv = vec![
            corridor_link_no_argv(11, "/opt/test/bin/farhelm"),
            corridor_link(10, CLAUDE_IMAGE, &["claude"]),
        ];
        let refusal =
            claude_corridor(&no_argv).expect_err("a reporter without argv evidence must refuse");
        assert!(refusal.contains("supported hook invocation"), "{refusal}");

        let alone = vec![corridor_link(
            10,
            "/opt/test/bin/farhelm",
            &claude_hook_argv(),
        )];
        let refusal =
            claude_corridor(&alone).expect_err("a reporter that is the root has no emitter");
        assert!(
            refusal.contains("reporter is itself the terminal root"),
            "{refusal}"
        );
    }
}
