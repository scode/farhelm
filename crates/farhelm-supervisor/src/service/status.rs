//! Reading a session's current state back out: what its status is, what a
//! restart would offer it, and the `SessionInfo` every reply is built
//! from.
//!
//! These are the read-out half of the state model the `service` module doc
//! describes — the half that answers "what happened to this session?" from
//! the entry's own durable record and sample cell, and its terminal's
//! evidence, which is the host runtime's state read from memory
//! ([`crate::hosts::HostStatus::evidence`]). Nothing here goes looking for
//! either one.
//!
//! The guarantee that shape buys holds for the SYNCHRONOUS
//! classification core — `session_status`, `entry_restart_offer`, and
//! `entry_info`, the three a reply is actually built from. None of those
//! consults the session map, and none issues an I/O round trip of its own;
//! each is a pure read of the entry. That is what lets a list pass
//! classify every entry under its own locks, and what makes the
//! classification testable against hand-built entries with no store and
//! no supervisor at all.
//!
//! PLAN_M6_75.md item 2's activity classification did not weaken the shape
//! either: the sampler's
//! [`ActivitySample`](crate::service::ticker::ActivitySample) rides the
//! ENTRY, so "which live status" is answered from what is already in hand —
//! no clock, no supervisor, no lookup. The absent clock is a deliberate
//! property rather than an accident of shape;
//! `agent_kind::screen_reader::QUIET_SAMPLES_BEFORE_IDLE` carries that
//! argument.
//!
//! Three claims a reader might over-generalize from that, all FALSE, and
//! the difference matters to anyone reasoning about what may run where:
//!
//! - "Nothing here does I/O" — no. `observe_entry` reads launch sentinels
//!   off disk; it is `async` and does not belong inside a lock hold. It
//!   sits here because it answers the same question, not because it shares
//!   the core's constraints.
//! - "Lock-free" — no. `entry_info` takes the per-ENTRY `outcome`, `activity`
//!   and `capture` mutexes, some through its helpers. Those are leaf mutexes
//!   held across no await, so they are safe to call from anywhere, but
//!   they are locks.
//! - "Uniform signature" — no. `observe_entry` takes the supervisor. The
//!   bare `&SessionEntry` shape describes the core, not every symbol in the
//!   file.
//!
//! The precedence rules these encode are the contract PLAN_M3.md items 2
//! and 3 define, and the full order is: a durably recorded **error**
//! outranks everything, including a terminal still reported alive (a
//! failed exec is a fact no probe can discover); then a launch sentinel
//! found THIS pass, for the same reason, while the recorded outcome still
//! permits launch evidence (a stop-annotated exit fences it out); then a
//! live terminal, which no non-error stored outcome may override; then,
//! with no terminal to ask, the stored outcome, which beats the blanket
//! exited-unknown fallback. A directly integrated agent adds two rungs just
//! below the recorded error (R-BDDCN): its runtime's own failure report, then
//! a host the runtime refused for good, which reads as unknown over every
//! outcome further down. A host that cannot be read
//! ([`TerminalEvidence::Unattributed`]) sits beside that ladder rather than
//! on it: nothing is inferred or recorded from it, and an unsettled outcome
//! reads as unknown. So does a recorded exit of a directly integrated agent
//! while its open runtime cannot tell whether the agent runs.
//! `session_status` and `observe_entry` carry the two halves of that order
//! and must agree.
//!
//! Keeping them in one module is what makes "a `SessionRenamed` reply
//! describes a session exactly as `ListSessions` would" a property of the
//! code rather than a promise maintained by hand.

use super::core::{SessionEntry, Supervisor};
use super::launch_artifacts::{
    append_launch_excerpt, read_launch_sentinel, sentinel_could_still_apply, stopped_before_start,
    wrapper_failure_detail,
};
use crate::agent_kind::screen_reader::ScreenState;
use crate::direct_agent::{DirectAgentHandle, DirectStatus, runtime::DirectReading};
use crate::hosts::HostTerminal;
use crate::store::{LastOutcome, SessionStore, Transition};
use anyhow::Context;
use farhelm_proto::{RestartOffer, SessionInfo, SessionStatus};
use std::path::Path;
use std::sync::Arc;

/// What status reads from a terminal its session owns: whether its program
/// has exited, and how, from the host runtime's exit record
/// (`crate::hosts::HostEvidence::Owned`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OwnedTerminal {
    /// The program has exited, and the terminal still holds what it left:
    /// a host whose exit record has been processed.
    pub(crate) dead: bool,
    /// The exit status, when the program is dead and exited with one.
    pub(crate) exit_code: Option<i32>,
}

/// What can be said about one recorded terminal, as far as it can be
/// attributed to the session that recorded it
/// (`crate::hosts::HostStatus::evidence`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TerminalEvidence {
    /// The terminal answers for this session's program: the host's runtime
    /// reads it, and its dead flag and exit status are this session's.
    Owned(OwnedTerminal),
    /// The terminal is gone: the host has ended, or there is none. The tick
    /// and reload can record the exit; screen sampling still requires
    /// positive ownership.
    Absent,
    /// The terminal may run this session's program, and nothing can be
    /// concluded about it: a host that may run but cannot be read (an
    /// unknown protocol or snapshot format, a connection that keeps ending:
    /// the plan's D-16). Neither liveness nor an exit can be concluded from
    /// it, so observers draw no inference and report an unresolved outcome
    /// as `Unknown`, the same way the stop, restart and delete verbs refuse
    /// to act on it, and nothing is recorded, a launch sentinel included,
    /// since the host may belong to a supervisor that can read it and will
    /// classify the launch itself. The ticker skips screen sampling.
    Unattributed,
}

impl From<crate::hosts::HostEvidence> for TerminalEvidence {
    fn from(evidence: crate::hosts::HostEvidence) -> Self {
        match evidence {
            crate::hosts::HostEvidence::Owned { dead, exit_code } => {
                TerminalEvidence::Owned(OwnedTerminal { dead, exit_code })
            }
            crate::hosts::HostEvidence::Absent => TerminalEvidence::Absent,
            crate::hosts::HostEvidence::Unattributed => TerminalEvidence::Unattributed,
        }
    }
}

/// The evidence for an entry's recorded terminal; no terminal at all is
/// [`TerminalEvidence::Absent`].
fn terminal_evidence(terminal: Option<&HostTerminal>) -> TerminalEvidence {
    terminal.map_or(TerminalEvidence::Absent, |host| host.evidence().into())
}

/// What an observer reads for a session's agent: its terminal's evidence,
/// or for a directly integrated agent its runtime's ([`direct_evidence`]).
///
/// Every path that asks whether a session's agent still runs reads this
/// rather than `entry.terminal`, which a directly integrated agent never
/// has: reading the terminal alone reports every live direct agent as gone.
///
/// A direct agent with no runtime concludes nothing unless its launch
/// provably has no host ([`super::core::RunCells::known_to_have_no_host`]).
/// Its host may run where nothing could reach it: an unconfirmed launch
/// whose socket folder was refused, say. Reading that as absent would let
/// the observer record the launch's sentinel as an Error with no address,
/// and the next reload would then never look for the host again (R-1PMHJ).
///
/// An entry that stands for a later launch or another agent's host
/// ([`super::core::RunCells::recovery`]) concludes nothing either, whatever
/// its handle says. That host's exit would describe the wrong run.
pub(super) fn entry_evidence(entry: &SessionEntry) -> TerminalEvidence {
    let direct = entry.direct.as_ref().map(DirectAgentHandle::status);
    entry_evidence_with_direct(entry, direct.as_ref())
}

/// [`entry_evidence`] from `direct`, one status of the entry's runtime when it
/// has one, so a row whose status was already read ([`session_status`]) judges
/// its evidence by the same rule without a second look.
fn entry_evidence_with_direct(
    entry: &SessionEntry,
    direct: Option<&DirectStatus>,
) -> TerminalEvidence {
    match direct {
        _ if entry.run.recovery.unreadable() => TerminalEvidence::Unattributed,
        Some(status) => direct_evidence(status),
        None if super::core::runs_direct(entry.info.agent_kind)
            && !entry.run.known_to_have_no_host() =>
        {
            TerminalEvidence::Unattributed
        }
        None => terminal_evidence(entry.terminal.as_ref()),
    }
}

/// A direct agent's runtime status as terminal evidence, so the observer
/// records a direct agent's exit, launch failure and Stop as it records a
/// terminal agent's: an exit the host recorded is a dead terminal with that
/// code, a host that has gone is an absent one, and a connected runtime
/// whose agent has not exited is a live one. Anything else (connecting,
/// a host that cannot be read, a closed runtime) concludes nothing, as an
/// unreadable terminal host does.
///
/// A witnessed exit stops counting once the runtime refused its host for
/// good or was closed ([`DirectStatus::agent_running`]): the agent answering
/// there now may be running, so neither the observer nor the listing may
/// conclude an end from it (R-1PMHJ). The launch's hold wait wants that exit
/// all the same, and reads it from the core itself
/// (`Supervisor::hold_settled`, R-PZH2F).
pub(crate) fn direct_evidence(status: &crate::direct_agent::DirectStatus) -> TerminalEvidence {
    use crate::direct_agent::runtime::Link;
    if let Some(exit) = status.core.as_ref().and_then(|core| core.exit)
        && status.agent_running() == Some(false)
    {
        return TerminalEvidence::Owned(OwnedTerminal {
            dead: true,
            exit_code: exit.code,
        });
    }
    match (&status.link, &status.core) {
        (Link::Gone, _) => TerminalEvidence::Absent,
        (Link::Connected, Some(_)) => TerminalEvidence::Owned(OwnedTerminal {
            dead: false,
            exit_code: None,
        }),
        (Link::Connected, None)
        | (Link::Connecting | Link::Unavailable { .. } | Link::Closed { .. }, _) => {
            TerminalEvidence::Unattributed
        }
    }
}

/// Compute one session's liveness for a `ListSessions` reply. This
/// function only ever reports what it can actually observe, never a guess:
/// a session with no terminal, or whose host has ended, has nothing live to
/// report, and only a host whose runtime reads it decides live-versus-
/// `Exited` from its own exit record. A host that cannot be read
/// ([`TerminalEvidence::Unattributed`]) may still run our agent, so a
/// session whose outcome is not already settled reports `Unknown` rather
/// than an exit that may never have happened.
///
/// ## Classification precedence (PLAN_M3.md items 2 and 3)
///
/// These rules apply only when the record can speak for the session.
/// If recovery has to withhold it, even a recorded error or exit can
/// describe a different agent. Report authoritative `Unknown` instead.
///
/// 1. A recorded **error** — the launch shim's exec-failure sentinel —
///    outranks every inference, because "the agent never started" is a
///    fact about THIS launch that no amount of probing can discover (an
///    unexec'd command leaves an ordinary dead terminal behind, exactly
///    like a command that ran and exited). PLAN_M3.md item 3 owns the
///    READER that ever writes this state; this PR only makes sure it
///    already sits above the inference so item 3 has nothing to
///    restructure. **The sentinel is deliberately not read here.**
/// 2. A live terminal decides live-versus-`Exited` exactly as M2 did — a
///    stored outcome never overrides something still observable. What the
///    record still contributes to a DEAD terminal is what the terminal
///    cannot hold: the stop annotation, and an exit code it does not have
///    (`known code wins`, matching the store's own monotonic enrichment
///    rule, so the live reading can never be the poorer of the two).
/// 3. With no terminal to ask, the recorded outcome speaks: `Interrupted`
///    (the reboot conversion) and `Exited` (a previously witnessed exit,
///    with the code and annotation it was witnessed with) are RETAINED
///    KNOWLEDGE, not guesses, and outrank M2's blanket exited-unknown.
/// 4. A `Launching` row with no terminal is `Unknown`, not `Exited`: R-158VX's
///    exited means the agent RAN, and a launch whose side effects were
///    never found has not established that. It stays pending for item 3's
///    sentinel (error) or item 6's reservation (retry) to resolve.
///    A dead terminal during an ambiguous restart is the same unknown
///    evidence: its exit code may belong to the previous generation, so it
///    must not be attributed to this launch.
/// 5. Anything else with no terminal — a stored `LastOutcome::Running` (the
///    durable record's own vocabulary, not the wire status that now
///    shares its name), or a stop whose sweep is in flight — falls back
///    to M2's honest `Exited { exit_code: None }`. A direct agent with no
///    runtime gets here only with proof that no host is left; without it
///    the row is `Unknown` ([`entry_evidence`]).
///
/// A directly integrated agent's runtime stands in for the terminal
/// ([`direct_evidence`]), and the runtime's own failure report ranks just
/// below rule 1: it is a fact about this launch, like the sentinel.
///
/// Next below both is a host the runtime refused for good
/// ([`DirectStatus::refused_for_good`], R-BDDCN): the session is `Unknown`,
/// with no annotation, over a live reading, a witnessed exit and even a
/// durably recorded `Exited` or `Interrupted`. Those describe a run that may
/// not be the one now behind the socket, and Stop, Restart and a Delete that
/// needs the agent ended all refuse such a host; a row reading `Exited` would
/// offer exactly the Delete that is refused, with no way to agree to stop the
/// agent. [`entry_info_with_direct`] marks that `Unknown` authoritative, so
/// the helm drops the `Exited` it had cached.
///
/// Rule 3 has one exception, for a recorded `Exited` of a directly integrated
/// agent whose runtime is open but can neither read the host nor say that it
/// is gone, as right after a supervisor restart (R-N0Z5E). Such a host may
/// be one that an earlier supervisor process refused, a refusal nothing
/// remembers, so the record alone does not let an Uninstall pass over it. The
/// session is a provisional `Unknown`, which the helm answers by keeping the
/// status it had cached (R-PR742), normally that same exit. A launch proven to
/// have no host left ([`super::core::RunCells::known_to_have_no_host`]) needs
/// no such reading, so its exit shows: without that, a host socket whose
/// folder cannot be used would block Uninstall even after a reboot.
///
/// ## Which live status (PLAN_M6_75.md item 2)
///
/// Rule 2 gives terminal evidence precedence for a live reading. The runtime
/// can still report live evidence after the child exits, until it processes
/// the exit record that follows the child's drained output. [`live_status`]
/// only picks running, waiting or idle from sampled screens. Nothing above
/// depends on which, so a wrong guess never moves a session across the
/// live/exited boundary.
///
/// The annotation returned alongside the status is R-ZKTPS's user-legible
/// qualifier ("stopped by user"), which lives with the recorded outcome
/// and therefore survives restarts and reboots. It is returned only for a
/// status that ends up `Exited`, or for the provisional `Unknown` that stands
/// in for a recorded exit: the helm keeps its cached `Exited` there but takes
/// every other field from this reply (R-PR742), so leaving the annotation out
/// would turn "stopped by user" into a plain exit. A session that has since
/// been relaunched into a live terminal must not still be labelled with how
/// its PREVIOUS run ended.
///
/// `direct` is one status of the entry's runtime, when it has one.
fn session_status(
    entry: &SessionEntry,
    direct: Option<&DirectStatus>,
) -> (SessionStatus, Option<String>) {
    // A retry can identify another agent after reload kept a settled
    // outcome. The outcome still describes the recorded run, but it says
    // nothing about the host that answered (R-6EKEX).
    if entry.run.recovery.unreadable() {
        return (SessionStatus::Unknown, None);
    }
    // The guard is held across the whole match rather than cloned out of:
    // this function is synchronous (no await can intervene) and every arm
    // only reads, so the clone would have bought nothing but an allocation
    // on the hottest path the list reply has.
    let recorded = entry.run.outcome.lock().expect("outcome mutex poisoned");
    // A directly integrated agent's runtime can know what no terminal can:
    // that the agent failed (its protocol closed, its session never
    // opened), with the agent's own words. That outranks every inference
    // below except a recorded launch error (rule 1), and even an exit the
    // host recorded: the failure explains it. Everything else goes through
    // the same precedence as a terminal's evidence ([`entry_evidence`]).
    //
    // One report yields to the record. ENDED_BEFORE_OPENING (R-BDDCN)
    // is also what a user's Stop during startup looks like from inside the
    // runtime, which cannot see the Stop. When the record holds that Stop,
    // the session is Exited with its annotation (R-158VX). A run that had
    // already failed before the Stop keeps its own report (R-N0Z5E).
    // Take the run identity and the protocol failure from one publication.
    // A reconnect can leave an old failure readable while the host cannot
    // be identified. The failure stays visible without authorizing a Stop.
    if !matches!(&*recorded, LastOutcome::Error { .. })
        && let Some(status) = direct
        && let Some(core) = &status.core
        && let Some(detail) = &core.error
        && !(core.ended_before_opening && user_stopped(&recorded))
    {
        return (
            SessionStatus::Error {
                detail: detail.clone(),
                failed_run: status.run_id(),
                agent_ended: error_agent_ended(entry, Some(status)),
            },
            None,
        );
    }
    // Rests on the runtime alone, ahead of the record and of any evidence:
    // no outcome short of Error survives a permanent refusal.
    if !matches!(&*recorded, LastOutcome::Error { .. })
        && direct.is_some_and(DirectStatus::refused_for_good)
    {
        return (SessionStatus::Unknown, None);
    }
    let live = match entry_evidence_with_direct(entry, direct) {
        TerminalEvidence::Owned(state) => Some(state),
        TerminalEvidence::Absent => None,
        // A settled outcome is retained knowledge and still speaks below; an
        // unsettled one has nothing observable to decide it.
        TerminalEvidence::Unattributed if !recorded.is_terminal() => {
            return (SessionStatus::Unknown, None);
        }
        // Except an exit that an open runtime has yet to confirm. An exit its
        // core witnessed is evidence and never gets here, and a closed
        // runtime will not look at the host again, so there the record keeps
        // speaking. An interruption does too: the reboot it stands for ended
        // the process. So does an exit recorded before a reboot.
        TerminalEvidence::Unattributed => match (&*recorded, direct) {
            (LastOutcome::Exited { annotation, .. }, Some(status))
                if !entry.run.known_to_have_no_host()
                    && !matches!(
                        status.link,
                        crate::direct_agent::runtime::Link::Closed { .. }
                    ) =>
            {
                return (SessionStatus::Unknown, annotation.clone());
            }
            _ => None,
        },
    };
    match (&*recorded, live) {
        // A reload or a retry after partial teardown can reach Gone before
        // adopting a core, and a create refusal never had a host: neither
        // has a run to name, and both say their agent ended, which is what
        // new consent takes from them.
        (LastOutcome::Error { detail }, _) => (
            SessionStatus::Error {
                failed_run: direct.and_then(DirectStatus::run_id),
                agent_ended: error_agent_ended(entry, direct),
                detail: detail.clone(),
            },
            None,
        ),
        // A live reading takes precedence over any exit annotation. The
        // annotation describes an ended run.
        (_, Some(state)) if !state.dead => (
            direct.map_or_else(|| live_status(entry), DirectStatus::session_status),
            None,
        ),
        (LastOutcome::Launching, Some(state)) if state.dead => (SessionStatus::Unknown, None),
        (recorded, Some(state)) => {
            let (recorded_code, annotation) = match recorded {
                LastOutcome::Exited {
                    exit_code,
                    annotation,
                } => (*exit_code, annotation.clone()),
                _ => (None, None),
            };
            (
                SessionStatus::Exited {
                    exit_code: state.exit_code.or(recorded_code),
                },
                annotation,
            )
        }
        (LastOutcome::Interrupted, None) => (SessionStatus::Interrupted, None),
        (
            LastOutcome::Exited {
                exit_code,
                annotation,
            },
            None,
        ) => (
            SessionStatus::Exited {
                exit_code: *exit_code,
            },
            annotation.clone(),
        ),
        (LastOutcome::Launching, None) => (SessionStatus::Unknown, None),
        (LastOutcome::Running | LastOutcome::StopRequested, None) => {
            (SessionStatus::Exited { exit_code: None }, None)
        }
    }
}

/// [`session_status`] with the runtime's status now.
#[cfg(test)]
pub(crate) fn session_status_now(entry: &SessionEntry) -> (SessionStatus, Option<String>) {
    let direct = entry.direct.as_ref().map(DirectAgentHandle::status);
    session_status(entry, direct.as_ref())
}

/// `agent_ended` for session `entry`'s listed `Error`, read from `direct`
/// (its runtime's status, when it has one): `true` only on authoritative
/// evidence that a directly integrated agent's process is gone, the
/// status module's rule (`status/CONTRACT.md`, R-CF6Z6).
///
/// That evidence is the runtime's own answer
/// ([`DirectStatus::agent_running`]: a gone host, or an exit an open runtime
/// witnessed on a host it has not refused), or, with no runtime and no
/// terminal, a launch proven to have no host
/// ([`super::core::RunCells::known_to_have_no_host`]). Everything else reads
/// `false`: a running agent, an unreadable host or one refused for good
/// (R-1PMHJ, R-BQ832), a closed runtime, and a direct session with no runtime
/// for any other reason, since neither proves anything about its process. A
/// terminal agent's `Error` is always `false`: `SessionStatus::has_ended`
/// already counts every such `Error` as ended (R-CF6Z6).
///
/// Every `Error` this module builds takes its flag from here, so the
/// runtime's report, the durable record and a cached launch error cannot
/// disagree about one run.
fn error_agent_ended(entry: &SessionEntry, direct: Option<&DirectStatus>) -> bool {
    if !super::core::runs_direct(entry.info.agent_kind) {
        return false;
    }
    match direct {
        Some(status) => status.agent_running() == Some(false),
        None => entry.terminal.is_none() && entry.run.known_to_have_no_host(),
    }
}

/// Whether the session's record holds a Stop the user asked for: its intent
/// still pending, or its annotated exit. A plain `Exited` is the agent ending
/// on its own, which a stop of an already-dead agent records without
/// crediting the user (`handlers::stop_session`).
fn user_stopped(recorded: &LastOutcome) -> bool {
    match recorded {
        LastOutcome::StopRequested
        | LastOutcome::Exited {
            annotation: Some(_),
            ..
        } => true,
        LastOutcome::Launching
        | LastOutcome::Running
        | LastOutcome::Exited {
            annotation: None, ..
        }
        | LastOutcome::Interrupted
        | LastOutcome::Error { .. } => false,
    }
}

/// Which of the three live statuses a session with a living terminal gets
/// (PLAN_M6_75.md item 2): what the session's screen reader concluded from
/// its most recent successful sample.
///
/// All per-harness knowledge lives in the readers
/// (`agent_kind::screen_reader`); this function only maps a stored
/// [`ScreenState`] onto the wire vocabulary, with one rule of its own: a
/// reloaded run reports `Unknown` until its first sample that is fresh
/// evidence, so the helm keeps its cached answer through the gap — except
/// that a recognized waiting prompt is reported at once, since it names
/// the interaction the user is asked for.
///
/// ## The pre-first-sample state
///
/// A new launch starts `Running` before sampling: its live terminal is
/// evidence of a newly started agent, and the default reading says working.
/// A reloaded terminal has no such fresh launch evidence, so it reports
/// `Unknown` while the helm retains the preceding cached status.
///
/// ## Stale readings this deliberately allows
///
/// A newly launched session that never gets sampled — because its screen
/// cannot be read on any tick — stays `Running`. A reloaded one stays
/// provisional instead. Both answers can remain stale while capture fails;
/// neither changes whether the terminal can be used. They are not purely
/// cosmetic, though (R-4MQ7F): the helm's idle auto-suspend reads them, so
/// a stuck reading keeps a sandbox awake.
/// Agent-requested prompt delivery is the narrow admission exception: after
/// probing its own live terminal, it refuses a Waiting or Unknown reading to avoid
/// knowingly typing into a dialog. The user's own terminal input stays ungated.
///
/// A directly integrated agent has no screen: its runtime's own status
/// (`crate::direct_agent::DirectStatus::session_status`) answers instead.
///
/// Only called for a live terminal ([`session_status`] decides liveness
/// first), which is what keeps a stale prompt on a dead terminal from
/// reading waiting.
/// No clock is read here, and none should be (see
/// `screen_reader::QUIET_SAMPLES_BEFORE_IDLE`). Runs under the entry's
/// `activity` mutex, a leaf lock held across no await and alongside no
/// other lock, for a field read.
pub(crate) fn live_status(entry: &SessionEntry) -> SessionStatus {
    if let Some(direct) = &entry.direct {
        return direct.status().session_status();
    }
    let activity = entry.run.activity.lock().expect("activity mutex poisoned");
    match activity.reading.state {
        ScreenState::Waiting => SessionStatus::Waiting,
        _ if activity.startup_provisional => SessionStatus::Unknown,
        ScreenState::Working => SessionStatus::Running,
        ScreenState::Idle => SessionStatus::Idle,
        // Never stored: the sampler keeps the previous reading when a
        // screen says nothing about the agent. Mapped anyway so the match
        // stays total without a panic.
        ScreenState::Unknown => SessionStatus::Unknown,
    }
}

/// What restarting this session would do to its conversation, computed
/// fresh from the snapshot and whatever identity is DURABLY claimed right
/// now.
///
/// Recomputed on every reply for the same reason `status` is: a capture
/// pass can upgrade a session from `NotCaptured` to `Resume` at any moment,
/// so the value stored in `SessionEntry::info` at create or reload is a
/// starting point rather than an answer. Reads only the COMMITTED identity
/// ([`super::capture::CaptureState::committed_conversation`]), which keeps
/// the offer from promising a resume that no stored value could fill.
#[cfg(test)]
pub(super) fn session_restart_offer(entry: &SessionEntry) -> RestartOffer {
    let continues_none = continues_no_conversation(entry);
    let capture = entry.run.capture.lock().expect("capture mutex poisoned");
    entry_restart_offer(entry, continues_none, &capture)
}

/// The restart offer of session `entry` with `capture` as its committed
/// identity: what the integration offers for it, unless the session's
/// current run is known to continue no conversation (`continues_none`,
/// [`continues_no_conversation`]), when Restart is not offered at all.
///
/// The one derivation every offer read from a live entry goes through
/// (the listing, the hint on a capture change, the warnings that Resume
/// resolves), so none of them promises a Restart the decision would
/// refuse.
///
/// Lock order: `continues_none` comes from [`continues_no_conversation`] or
/// [`DirectAgentHandle::reading`], which take the runtime's state lock. The listing reads it before it
/// locks the capture, but [`super::capture::advance_capture`] reads it
/// while its callers hold the capture mutex, so the runtime's lock is
/// taken inside a capture mutex there. A runtime withdrawing a capture
/// therefore releases its state lock before taking the capture mutex.
pub(crate) fn entry_restart_offer(
    entry: &SessionEntry,
    continues_none: bool,
    capture: &super::capture::CaptureState,
) -> RestartOffer {
    if continues_none {
        return RestartOffer::NotCaptured;
    }
    entry.snapshot.restart_offer(
        capture.committed_conversation(),
        capture.committed_ownership_version().unwrap_or(0),
    )
}

/// A skipped hook explains only the absence of an identity. Even an unverified identity can yield
/// NotCaptured, but its verification failure has nothing to do with how this run started.
pub(super) fn tracking_blocker(
    offer: RestartOffer,
    captured: Option<&str>,
    skip: Option<farhelm_proto::TrackingSkip>,
) -> Option<farhelm_proto::TrackingSkip> {
    skip.filter(|_| offer == RestartOffer::NotCaptured && captured.is_none())
}

/// Compute both fields under the same capture lock for listings and change hints.
pub(super) fn restart_fields(
    entry: &SessionEntry,
    continues_none: bool,
    capture: &super::capture::CaptureState,
) -> (RestartOffer, Option<farhelm_proto::TrackingSkip>) {
    let offer = entry_restart_offer(entry, continues_none, capture);
    (
        offer,
        tracking_blocker(
            offer,
            capture.committed_conversation(),
            entry.run.tracking_skip,
        ),
    )
}

/// Whether session `entry`'s current run is a directly integrated agent
/// known to continue no conversation: its `initialize` advertised neither
/// resume nor load (`DirectAgentHandle::continues_no_conversation`).
///
/// Restart is not offered while this holds (R-3XDE5, `direct_agent`
/// `CONTRACT.md` R-A6JEC): a plain Restart runs the same launch, whose
/// agent would fail it the same way. The session's capture is kept, not
/// withdrawn, so a Restart with a launch whose agent can continue still
/// resumes it. The flag lives in the run's checkpointed driver state, so
/// it holds again once a starting supervisor's runtime has adopted the
/// host; until then it reads `false` and the stored capture's own offer
/// shows. A runtime whose host is gone, or that found its host unusable
/// for good, keeps what its dropped core knew, so it still answers as the
/// run's agent did.
///
/// The flag's change sends no sessions hint of its own: it only matters
/// for a session with a capture an earlier run made, whose run is then a
/// Restart that fails in the same step (`DirectStart::restart`), or a run
/// a starting supervisor adopts; both change the listed status, which
/// hints (`Supervisor::watch_direct_status`).
pub(crate) fn continues_no_conversation(entry: &SessionEntry) -> bool {
    entry
        .direct
        .as_ref()
        .is_some_and(crate::direct_agent::DirectAgentHandle::continues_no_conversation)
}

/// Whether a session's agent has nothing left to show it by
/// (`SessionInfo::terminal_missing`, R-NMG3V): a terminal agent's terminal
/// ([`agent_terminal_missing`]), or a directly integrated agent's host, which
/// is missing only once nothing serves it. A direct session with no runtime
/// has no host this supervisor knows of, so it is missing too.
pub(super) fn entry_terminal_missing(entry: &SessionEntry) -> bool {
    match &entry.direct {
        Some(direct) => direct.status().host_missing(),
        None => agent_terminal_missing(entry.terminal.as_ref()),
    }
}

/// The agent terminal is missing if there is no handle or its runtime knows the host went away.
/// A host that is unreadable may recover, and an exited agent's host can still hold the screen.
pub(super) fn agent_terminal_missing(terminal: Option<&HostTerminal>) -> bool {
    terminal.is_none_or(|terminal| matches!(terminal.liveness(), crate::hosts::Liveness::Gone))
}

/// One entry as a reply must describe it: stored metadata and the current
/// status, tabs and restart offer. A gone host is missing even while the
/// entry retains its handle. An unavailable host can still be readopted.
///
/// `last_activity_at` is refreshed here too. It is stored, and this is a
/// plain read of the entry's live cell rather than a recomputation. It needs refreshing for a
/// mechanical reason only — the entry is immutable behind its `Arc`, so
/// the ticker advances a cell beside `info` rather than `info` itself.
///
/// The single place that shape is defined, shared by `ListSessions` and by
/// the single-session replies that must match it (`SessionRenamed`, whose
/// own protocol docs promise a `SessionInfo` "built the same way
/// `ListSessions` builds one"). Two copies would drift, and the drift
/// would be invisible: both would still be `SessionInfo`s, differing only
/// in which fields told the truth.
///
/// A cached launch failure outranks terminal-derived status even when recording
/// was unavailable, but only while the mirrored outcome could still accept
/// launch evidence. A completed stop cannot be overwritten by an observer's
/// now-uncommittable fallback. Replies never touch launch artifacts themselves.
pub(crate) fn entry_info(entry: &SessionEntry) -> SessionInfo {
    entry_info_and_failed_run(entry).0
}

/// An in-flight request names the run the user saw. Its identity survives
/// an exit even when missing tab records force the public row to Unknown.
/// Take both from the same reading so a later failure cannot satisfy an
/// earlier request. The identity says nothing about permission to close tabs.
pub(super) fn entry_info_and_failed_run(
    entry: &SessionEntry,
) -> (SessionInfo, Option<farhelm_proto::FailedRun>) {
    let direct = entry.direct.as_ref().map(DirectAgentHandle::reading);
    project_entry(entry, direct.as_ref(), true)
}

/// The last observation from a gone host, if no newer report supersedes
/// it. Only the current runtime knows what its host reported. Its live
/// conversation (including a clear still awaiting a checkpoint) can
/// displace older evidence but must never become the fallback itself.
///
/// This also supplies the observation to keep across another attempt,
/// even when the runtime just closed. Visibility depends on the link
/// separately, below.
pub(super) fn gone_conversation<'a>(
    entry: &'a SessionEntry,
    direct: Option<&'a DirectReading>,
) -> Option<&'a str> {
    if let Some(reading) = direct {
        // A lost clear or an unconfirmed root supersedes the previous
        // launch's ID even though neither supplies a new one.
        if reading.lost_clear {
            return None;
        }
        if let Some(id) = reading.conversation.as_deref() {
            return reading.status.host_missing().then_some(id);
        }
    }
    entry.run.previous_gone_conversation.as_deref()
}

/// A host that is still connecting or that we can't read keeps its own
/// explanation, even if a previous launch left an ID behind.
pub(super) fn can_name_gone_conversation(status: &DirectStatus) -> bool {
    use crate::direct_agent::runtime::Link;
    matches!(status.link, Link::Gone | Link::Connected)
}

/// The one conversation Restart can name when the session has no capture.
/// Keep this check shared with the refusal, but let each caller supply its
/// own capture (the listing's mirror or Restart's durable snapshot).
pub(super) fn unsaved_conversation<'a>(
    entry: &'a SessionEntry,
    direct: Option<&'a DirectReading>,
    offer: RestartOffer,
    captured: Option<&str>,
) -> Option<&'a str> {
    if offer != RestartOffer::NotCaptured
        || captured.is_some()
        || direct.is_some_and(|reading| {
            reading.continues_none || !can_name_gone_conversation(&reading.status)
        })
    {
        return None;
    }
    gone_conversation(entry, direct)
        .filter(|id| crate::agent_kind::accepts_reported_conversation(entry.snapshot.kind, id))
}

/// [`entry_info`] from one reading of the entry's runtime. Bulk
/// Replace must not check one moment of a run and build the row from another.
pub(super) fn entry_info_with_direct(
    entry: &SessionEntry,
    reading: Option<&DirectReading>,
) -> SessionInfo {
    project_entry(entry, reading, true).0
}

/// For an in-place bulk Replace only. A failed tab listing can hide
/// an agent's exit from the public row. That exit still counts when
/// judging whether the agent alone can be replaced.
pub(super) fn agent_info_with_direct(
    entry: &SessionEntry,
    reading: Option<&DirectReading>,
) -> SessionInfo {
    project_entry(entry, reading, false).0
}

/// Resolve failure precedence once for the listing and the run guard.
/// Only the listing must conceal an exit while tabs are unaccounted for.
fn project_entry(
    entry: &SessionEntry,
    reading: Option<&DirectReading>,
    include_tabs: bool,
) -> (SessionInfo, Option<farhelm_proto::FailedRun>) {
    let continues_none = reading.is_some_and(|direct| direct.continues_none);
    let direct = reading.map(|direct| &direct.status);
    let mut info = entry.info.clone();
    info.terminal_missing = direct.map_or_else(
        || agent_terminal_missing(entry.terminal.as_ref()),
        DirectStatus::host_missing,
    );
    // List and rename replies read the same run cell; the immutable entry was
    // built before any footer was sampled and must not freeze that first value.
    let activity = entry.run.activity.lock().expect("activity mutex poisoned");
    // A directly integrated agent has no footer to sample; its runtime's
    // latch stands in for it (R-3CZP5).
    info.screen_yolo = activity.screen_yolo || direct.is_some_and(DirectStatus::yolo_latched);
    // Rename can arrive on either side of a Restart reply. Identify the
    // launch whose settings and latch we sampled, even before a terminal
    // has any output or a direct runtime has a core.
    info.launch_order = farhelm_proto::LaunchOrder::Known(entry.generation);
    info.permission_summary =
        (entry.snapshot.kind.stream_kind() == farhelm_proto::StreamKind::DirectAgent).then(|| {
            let mut summary = direct
                .and_then(DirectStatus::permission_summary)
                .unwrap_or_default();
            summary.listed_generation = Some(entry.generation);
            summary
        });
    info.claude_trust_prompt = activity.claude_trust_prompt;
    info.workspace_trust_prompt = activity.workspace_trust_prompt;
    info.restart_settling =
        direct.map_or(activity.restart_settling, DirectStatus::restart_settling);
    drop(activity);
    {
        // A later tick can still save a published conversation after its
        // host goes. The offer and the explanation must agree on that save.
        let capture = entry.run.capture.lock().expect("capture mutex poisoned");
        (info.restart_offer, info.tracking_skip) = restart_fields(entry, continues_none, &capture);
        info.unsaved_conversation = unsaved_conversation(
            entry,
            reading,
            info.restart_offer,
            capture.committed_conversation(),
        )
        .map(str::to_owned);
    }
    // The entry's `info` froze this at build time (creation, reload, or
    // restart); the sampler has been advancing the cell beside it ever
    // since. Overwritten here rather than kept in sync on the entry
    // because a `SessionEntry` is immutable behind its `Arc` — the same
    // reason `status` and `restart_offer` are recomputed above. Unlike
    // those, this is a READ of a value the ticker decided, not a fresh
    // computation: nothing on the reply path may mint an activity time.
    info.last_activity_at = entry
        .session
        .last_activity_at
        .load(std::sync::atomic::Ordering::Relaxed);
    info.last_work_started_at = entry
        .session
        .last_work_started_at
        .load(std::sync::atomic::Ordering::Relaxed);
    // Notifications are recorded long after the entry was built, so the
    // clone carries whatever the entry started with; the session's cell is
    // the current list (`SessionCells::notifications`).
    info.notifications = super::notifications::notification_wire(
        &entry
            .session
            .notifications
            .lock()
            .expect("notification cell poisoned"),
    );
    // Recovery publishes the tabs before clearing this flag. Read it first
    // so a listing racing recovery either hides the exit or sees the recovered
    // shells. Pairing an old empty list with a newly cleared flag could let
    // Uninstall treat a session with a running shell as finished.
    let unread_tabs = include_tabs
        && entry
            .session
            .unread_tabs
            .load(std::sync::atomic::Ordering::Acquire);
    // Tabs are not stored anywhere at all (`SessionInfo::tabs`): the list is
    // the session's own cell, in the order they were opened. An exited one
    // is hidden: R-X6VMT reaps a tab whose process exited, and the ticker's
    // reap may lag this reply by a tick — hiding the corpse here is what
    // keeps the listing honest in that window.
    if include_tabs {
        info.tabs = super::core::listed_host_tabs(&entry.session.host_tabs, false);
    } else {
        info.tabs.clear();
    }
    let (mut status, mut annotation) = session_status(entry, direct);
    let launch_error = entry
        .run
        .launch_error
        .lock()
        .expect("launch-error mutex poisoned")
        .clone();
    let launch_error = launch_error.filter(|error| {
        // A cached failure is about the same run as the withheld outcome.
        if entry.run.recovery.unreadable() {
            return false;
        }
        // An observer can publish its cache after Stop has already committed.
        // Recheck the outcome on the read side instead of relying on cache
        // cleanup or on the observer's earlier eligibility decision. The
        // cache mutex has been released before taking this outcome lock.
        let applicable =
            error.applies_to(&entry.run.outcome.lock().expect("outcome mutex poisoned"));
        if !applicable {
            // That fence may have committed after the first status read.
            // Refresh its status too, so rejecting a stale error cannot lose
            // the new durable failure or stop annotation. No guard is held.
            (status, annotation) = session_status(entry, direct);
        }
        applicable
    });
    // A concurrent observer can retain a fallback after another writer has
    // committed Error. Durable failure still wins, including its stored detail.
    if matches!(status, SessionStatus::Error { .. }) {
        info.status = status;
        info.annotation = annotation;
    } else if let Some(detail) = launch_error {
        info.status = SessionStatus::Error {
            failed_run: direct.and_then(DirectStatus::run_id),
            agent_ended: error_agent_ended(entry, direct),
            detail: detail.detail,
        };
        info.annotation = None;
    } else {
        info.status = status;
        info.annotation = annotation;
    }
    // The agent's exit is still durable. It cannot vouch for shells whose
    // records we could not list, so keep the session out of ended actions.
    // A kept agent's initial screen sample or chat reconnect is still
    // provisional. Only replacing an ended status invalidates the cache.
    // A chat can report a protocol failure while its agent still runs.
    // Keep that error and its run identity so a Stop cannot target a
    // different run just because we couldn't list the tabs.
    let failed_run = info.failed_run();
    let hidden_end = unread_tabs && info.agent_known_ended();
    if hidden_end {
        info.status = SessionStatus::Unknown;
        info.annotation = None;
    }
    // Decided from the final status: an Error above replaces the Unknown of a
    // refused host, and must not carry the mark.
    info.unknown_authoritative = info.status == SessionStatus::Unknown
        && (direct.is_some_and(|status| {
            status.refused_for_good() || entry.run.recovery.awaiting_first_state(status)
        }) || entry.run.recovery.unreadable()
            || hidden_end);
    // A dead terminal can retain its last rendered question. It is no longer a
    // live opportunity to answer, so do not advertise the checkout setting.
    info.claude_trust_prompt &= info.status.is_live();
    info.workspace_trust_prompt &= info.status.is_live();
    // A launch failure or exit can outrank a still-starting runtime.
    info.restart_settling &= info.status == SessionStatus::Running;
    // Derive both flags from the same reading as the status. A launch
    // error can outrank the runtime's own reading.
    info.has_background_work =
        !info.status.has_ended() && direct.is_some_and(DirectStatus::has_background_work);
    info.background_work_unknown =
        !info.status.has_ended() && direct.is_some_and(DirectStatus::background_work_unknown);
    (info, failed_run)
}

/// What this observation should offer the durable record, or `None` when
/// there is nothing worth telling the store.
///
/// Only the OBSERVATION is decided here; whether it changes anything is
/// [`Transition::apply`]'s call, inside the transaction. Terminal evidence
/// adds nothing to `Interrupted`, `Error`, or an exit with a known code.
/// A `Launching` row with no terminal offers no transition either, since
/// the row still needs evidence that its launch ran.
pub(crate) fn observation(
    recorded: &LastOutcome,
    live: Option<OwnedTerminal>,
) -> Option<Transition> {
    match live {
        Some(state) if !state.dead => None,
        Some(state) => {
            let exit_code = state.exit_code;
            match recorded {
                // A dead terminal during an ambiguous restart may belong to
                // the previous generation. It cannot establish that this launch
                // ran and exited, so do not offer an exit transition.
                LastOutcome::Launching => None,
                // An already-recorded exit still accepts a code that only
                // now arrived (monotonic enrichment).
                LastOutcome::Exited {
                    exit_code: recorded_code,
                    ..
                } if recorded_code.is_none() && exit_code.is_some() => {
                    Some(Transition::ObservedExit {
                        stopped_before_start: false,
                        exit_code,
                    })
                }
                _ if recorded.is_terminal() => None,
                _ => Some(Transition::ObservedExit {
                    stopped_before_start: false,
                    exit_code,
                }),
            }
        }
        None => matches!(recorded, LastOutcome::Running | LastOutcome::StopRequested).then_some(
            Transition::ObservedExit {
                stopped_before_start: false,
                exit_code: None,
            },
        ),
    }
}

/// Launch evidence and the generation-fenced transition one observer found.
/// The tick, liveness wake and deterministic seam collect these before
/// committing a batch; replies only read the resulting durable and memory state.
pub(crate) struct EntryObservation {
    /// Every applicable launch read succeeded and found no failure after an
    /// owned terminal died, or after its boot ended (including already-exited runs). The caller may
    /// settle future reads only once this entry's terminal outcome is durable.
    pub(crate) settle_launch_reads: bool,
    /// A launch-sentinel, wrapper-failure or interrupted-preparation detail found for this
    /// entry NOW. Outranks ordinary status while its provenance still applies
    /// to the current outcome, whether or not the matching transition commits — see
    /// the generation-local launch-error mirror read by [`entry_info`].
    pub(crate) sentinel: Option<String>,
    /// Whether the cached detail came from terminal-based inference. A Stop may
    /// commit during its reads, so this provenance must survive publication.
    pub(crate) inferred: bool,
    /// The transition this observation wants committed, or `None`
    /// when nothing changed or this supervisor may not record.
    pub(crate) transition: Option<Transition>,
    /// This entry is ALREADY durably `Error`: there is nothing left to
    /// witness, and its launch artifacts are due for the idempotent
    /// cleanup a crash between an earlier commit and its cleanup can
    /// leave behind. The caller skips cleanup once its success latch is set.
    pub(crate) settled_error: bool,
}

/// Explain incomplete setup only after an accepted terminal has stopped.
/// Callers establish dead-or-absent liveness first; an in-progress state is
/// normal while Git or the hook still runs. Durable terminal provenance keeps
/// a preterminal pending create from becoming launch evidence merely because
/// its preparation has not run yet. Membership alone gives no setup duty:
/// borrowers deliberately use the checkout's current contents.
/// Generation matching also prevents a stale polling entry from borrowing a
/// newer restart's accepted terminal as evidence about the old launch. The store
/// reads acceptance and provenance together, so concurrent Delete cannot leave
/// this observer comparing a removed session against its retained origin row.
pub(crate) async fn interrupted_preparation_detail(
    state_dir: &Path,
    store: &SessionStore,
    session_id: &str,
    generation: i64,
) -> anyhow::Result<Option<String>> {
    let Some(origin) = store.preparation_origin(session_id, generation).await? else {
        return Ok(None);
    };
    let path = crate::launch::preparation_state_path(state_dir, &origin.id);
    let detail = match crate::launch::read_preparation_state(&path, &origin.id) {
        Ok(Some(record)) if record.state == crate::launch::PreparationState::Ready => {
            return Ok(None);
        }
        Ok(Some(_)) => "checkout preparation did not finish before its terminal stopped",
        Ok(None) => "checkout preparation evidence is missing after its terminal stopped",
        Err(_) => "checkout preparation evidence is unreadable after its terminal stopped",
    };
    Ok(Some(format!(
        "{detail}; clone and post-clone hook will not be repeated automatically"
    )))
}

/// Classify terminal and launch evidence without committing it.
///
/// The timer and wake share this precedence: durable Error is settled;
/// a shim failure, wrapper failure or incomplete accepted preparation outranks
/// an inferred exit. A pending Stop excludes wrapper and preparation inference
/// because its own kill leaves that same evidence; a direct shim report still
/// wins until Stop's annotated exit commits. A host that cannot be read
/// records nothing at all.
/// Callers batch transitions, mirror committed outcomes and retain uncommitted
/// error details for replies. An unreadable sentinel returns an error so the
/// observer can log and retry without recording a possibly false exit.
/// Successful negative reads can become final only after owned terminal death
/// or proof that this launch's boot ended and durable terminal classification.
/// The caller finishes that contract after committing any proposed outcome.
pub(crate) async fn observe_entry(
    sup: &Supervisor,
    entry: &Arc<SessionEntry>,
) -> anyhow::Result<EntryObservation> {
    let recorded = entry
        .run
        .outcome
        .lock()
        .expect("outcome mutex poisoned")
        .clone();
    let evidence = entry_evidence(entry);
    if matches!(recorded, LastOutcome::Error { .. }) {
        return Ok(EntryObservation {
            sentinel: None,
            inferred: false,
            transition: None,
            settled_error: true,
            settle_launch_reads: false,
        });
    }
    // An unreadable host records nothing durable, not even a sentinel: the
    // plan's D-16 leaves it to whoever can read it.
    let live = match evidence {
        TerminalEvidence::Owned(state) => Some(state),
        TerminalEvidence::Absent => None,
        TerminalEvidence::Unattributed => {
            return Ok(EntryObservation {
                sentinel: None,
                inferred: false,
                transition: None,
                settled_error: false,
                settle_launch_reads: false,
            });
        }
    };

    // Two different questions, deliberately not one: "no live
    // process" (which a sentinel check needs) and "a terminal that
    // EXISTS and is dead" (which the wrapper-failure classifier
    // needs — see its docs for why an absent one must not qualify).
    let dead_or_absent = live.is_none_or(|state| state.dead);
    let terminal_dead = live.is_some_and(|state| state.dead);

    // A sentinel is READ regardless of whether this supervisor
    // `may_record()` (item 2 of the review-swarm fix batch): a
    // degraded supervisor still has standing to REPORT what it can
    // read, even though it must not WRITE a conclusion it has no
    // standing to store — which is why `sentinel` and `transition`
    // below are set independently.
    let mut settle_launch_reads = false;
    // A failed spec or waypoint read proves nothing either way. The observation
    // still goes ahead, as it did before reads could settle, so the exit is
    // recorded from the terminal; only settlement waits for successful evidence reads.
    let mut launch_evidence_inconclusive = false;
    if sentinel_could_still_apply(&recorded)
        && dead_or_absent
        && !entry
            .run
            .launch_reads_settled
            .load(std::sync::atomic::Ordering::Relaxed)
    {
        let found = read_launch_sentinel(&sup.state_dir, &entry.info.id, entry.generation)
            .await
            .with_context(|| {
                format!("could not read session {}'s launch sentinel", entry.info.id)
            })?;
        let inferred = found.is_none();
        let mut detail = match found {
            Some(detail) => Some(detail),
            None if recorded == LastOutcome::StopRequested => None,
            // The wrapper-failure shape: no sentinel, a terminal that is
            // present and dead, and a launch spec nothing consumed.
            None => match wrapper_failure_detail(
                &sup.state_dir,
                &entry.info.id,
                entry.generation,
                entry.scope.is_some(),
                terminal_dead,
                live.and_then(|state| state.exit_code),
            )
            .await
            {
                Ok(Some(detail)) => Some(append_launch_excerpt(entry, detail)),
                Ok(None) => None,
                Err(_) => {
                    launch_evidence_inconclusive = true;
                    None
                }
            },
        };
        if detail.is_none() && recorded != LastOutcome::StopRequested {
            detail = interrupted_preparation_detail(
                &sup.state_dir,
                &sup.store,
                &entry.info.id,
                entry.generation,
            )
            .await?;
        }
        if let Some(detail) = detail {
            // An in-memory Terminal can precede durable confirmation when
            // create's confirmation write fails. Preserve its accepted terminal
            // address with the error: wrapper failures have no sentinel to
            // keep that provenance alive after the physical terminal
            // disappears.
            let transition = sup.may_record().then(|| Transition::SentinelError {
                inferred,
                detail: detail.clone(),
                address: entry.recorded_address(),
            });
            return Ok(EntryObservation {
                sentinel: Some(detail),
                inferred,
                transition,
                settled_error: false,
                settle_launch_reads: false,
            });
        }
        // The shim finishes its evidence writes before its terminal becomes
        // dead. An absent terminal in the same boot is not that proof: the
        // shim may still run. A recorded reboot ends
        // the writers of already-exited runs too; preserve Interrupted as
        // equivalent proof for rows migrated without the new boot-finality bit.
        settle_launch_reads = sup.may_record()
            && !launch_evidence_inconclusive
            && (terminal_dead
                || entry.run.launch_boot_ended
                || matches!(recorded, LastOutcome::Interrupted));
    }

    let transition = if sup.may_record() {
        let mut transition = observation(&recorded, live);
        // Read even when the cached outcome still says Running: a Stop may
        // have committed its intent while this observer awaited evidence.
        // The store chooses whether this exit needs an annotation.
        if let Some(Transition::ObservedExit {
            stopped_before_start: choice,
            ..
        }) = &mut transition
        {
            *choice = stopped_before_start(&sup.state_dir, &entry.info.id, entry.generation).await;
        }
        transition
    } else {
        None
    };
    Ok(EntryObservation {
        sentinel: None,
        inferred: false,
        transition,
        settled_error: false,
        settle_launch_reads,
    })
}

#[cfg(test)]
mod tests {
    use super::super::core::tests::{a_terminal, entry_with};
    use super::session_status_now as session_status;
    use super::*;
    use crate::agent_kind::IntegrationSnapshot;
    use crate::agent_kind::screen_reader::QUIET_SAMPLES_BEFORE_IDLE;
    use crate::service::ticker::ActivitySample;
    use farhelm_proto::AgentKind;

    /// A completed Stop fences out preparation errors published late by the
    /// observer, while unsettled outcomes must still expose a cached failure.
    /// Exercise the reply builder with both cells already populated: relying
    /// on observer cleanup would miss the cache-after-commit publication order.
    #[farhelm_testtrace::test]
    fn cached_launch_error_respects_committed_outcome_fences() {
        let cached = "checkout preparation failed";
        let pending_error = SessionStatus::Error {
            failed_run: None,
            detail: cached.into(),
            agent_ended: false,
        };
        let cases = [
            (LastOutcome::Launching, pending_error.clone(), None),
            (LastOutcome::Running, pending_error.clone(), None),
            (LastOutcome::StopRequested, pending_error.clone(), None),
            (
                LastOutcome::Exited {
                    exit_code: Some(1),
                    annotation: None,
                },
                pending_error.clone(),
                None,
            ),
            (LastOutcome::Interrupted, pending_error, None),
            (
                LastOutcome::Exited {
                    exit_code: Some(0),
                    annotation: Some("stopped by user".into()),
                },
                SessionStatus::Exited { exit_code: Some(0) },
                Some("stopped by user"),
            ),
            (
                LastOutcome::Error {
                    detail: "durable failure".into(),
                },
                SessionStatus::Error {
                    failed_run: None,
                    detail: "durable failure".into(),
                    agent_ended: false,
                },
                None,
            ),
        ];
        for (outcome, expected, annotation) in cases {
            let entry = entry_with(None, outcome.clone());
            *entry.run.launch_error.lock().expect("launch-error mutex") =
                Some(super::super::launch_artifacts::LaunchError {
                    detail: cached.into(),
                    inferred: false,
                });
            let reply = entry_info(&entry);
            assert_eq!(reply.status, expected, "recorded outcome: {outcome:?}");
            assert_eq!(
                reply.annotation.as_deref(),
                annotation,
                "recorded outcome: {outcome:?}"
            );
        }
    }

    /// A cached inference can arrive after Stop committed during evidence I/O.
    /// Reply construction must reject it from the current pending state, while
    /// preserving a direct shim report and ordinary degraded-mode inference.
    #[farhelm_testtrace::test]
    fn pending_stop_filters_only_inferred_cached_launch_errors() {
        for outcome in [LastOutcome::Running, LastOutcome::StopRequested] {
            for inferred in [false, true] {
                let entry = entry_with(None, outcome.clone());
                let baseline = entry_info(&entry);
                *entry.run.launch_error.lock().unwrap() =
                    Some(super::super::launch_artifacts::LaunchError {
                        detail: "launch evidence".into(),
                        inferred,
                    });
                let reply = entry_info(&entry);
                if outcome == LastOutcome::StopRequested && inferred {
                    assert_eq!(reply.status, baseline.status);
                    assert_eq!(reply.annotation, baseline.annotation);
                } else {
                    assert_eq!(
                        reply.status,
                        SessionStatus::Error {
                            failed_run: None,
                            detail: "launch evidence".into(),
                            agent_ended: false,
                        }
                    );
                }
            }
        }
    }

    /// An entry with a live terminal whose sample cell has been filled in
    /// by hand, standing in for whatever the ticker would have written.
    ///
    /// The counts are set directly rather than by replaying
    /// `ActivitySample::observe`, because these tests are about how the
    /// CLASSIFIER reads a cell; driving them through the sampler would make
    /// every case depend on its change detection as well, which has its own
    /// tests next to it.
    fn entry_sampled(
        kind: AgentKind,
        samples: u64,
        unchanged_streak: u64,
        tail: Option<&str>,
    ) -> SessionEntry {
        let entry = entry_with(Some(a_terminal()), LastOutcome::Running);
        {
            let mut activity = entry.run.activity.lock().expect("activity mutex");
            activity.set_for_test(kind, samples, unchanged_streak, tail);
        }
        SessionEntry {
            snapshot: IntegrationSnapshot {
                custom_reporting: None,
                restart_compatibility_refusal: None,
                kind,
                wrapper_prefix_words: 0,
                resume_template: None,
            },
            ..entry
        }
    }

    /// A Claude Code approval dialog as it renders at the bottom of a
    /// terminal: the question, then the numbered answers. Shares one fixture
    /// between the classifier tests here and nothing else — the per-kind
    /// recognition itself is pinned in `agent_kind`, and what this file
    /// tests is that the wiring reaches it at all.
    const CLAUDE_APPROVAL_TAIL: &str = "\
 Bash command
   rm -rf build
 Do you want to proceed?
 ❯ 1. Yes
   2. No
 Esc to cancel · Tab to amend";

    /// A terminal in the given state with no host behind it
    /// (`HostTerminal::fixed_for_test`): running, or dead with `exit_code`.
    /// The classification tests below are about liveness and the durable
    /// record, so they put the same entry on terminals in different states
    /// ([`on`]). Made within a tokio runtime, as such a handle must be.
    fn terminal_in(dead: bool, exit_code: Option<i32>) -> HostTerminal {
        use terminal_host::protocol::ChildExit;
        HostTerminal::fixed_for_test(if dead {
            crate::hosts::Liveness::Exited {
                exit: exit_code.map_or(ChildExit::Signal(9), ChildExit::Code),
            }
        } else {
            crate::hosts::Liveness::Running { child: None }
        })
    }

    /// A terminal whose host has ended, which status reads as no terminal.
    fn gone_terminal() -> HostTerminal {
        HostTerminal::fixed_for_test(crate::hosts::Liveness::Gone)
    }

    /// The recovery card needs a positive report that the host is gone.
    /// Inaccessible or exited terminals can still offer their saved screen.
    #[farhelm_testtrace::test]
    async fn listing_marks_a_gone_terminal_missing_even_if_its_handle_is_retained() {
        let entry = entry_with(None, LastOutcome::Running);
        let unavailable = HostTerminal::fixed_for_test(crate::hosts::Liveness::Unavailable {
            reason: crate::hosts::Unavailability::Busy,
            peer: None,
        });
        assert!(entry_info(&entry).terminal_missing);
        assert!(entry_info(&on(&entry, &gone_terminal())).terminal_missing);
        assert!(!entry_info(&on(&entry, &unavailable)).terminal_missing);
        assert!(!entry_info(&on(&entry, &terminal_in(true, Some(0)))).terminal_missing);
    }

    /// `entry` on `terminal`: the same cells (outcome, samples), with
    /// `terminal` as its agent terminal.
    fn on(entry: &SessionEntry, terminal: &HostTerminal) -> SessionEntry {
        SessionEntry {
            info: entry.info.clone(),
            terminal: Some(terminal.clone()),
            direct: None,
            run: entry.run.clone(),
            session: entry.session.clone(),
            snapshot: entry.snapshot.clone(),
            canonical_cwd: entry.canonical_cwd.clone(),
            generation: entry.generation,
            agent_instance: entry.agent_instance.clone(),
            scope: entry.scope.clone(),
        }
    }

    /// A current Codex interrupt hint is stronger evidence than three quiet
    /// comparisons, but an approval question is stronger still: it tells the
    /// user which interaction is presently required.
    #[farhelm_testtrace::test]
    async fn codex_working_hint_prevents_idle_but_waiting_still_wins() {
        let live = terminal_in(false, None);
        let entry = entry_sampled(
            AgentKind::Codex,
            8,
            QUIET_SAMPLES_BEFORE_IDLE,
            Some("Working (4s • esc to interrupt)\n\n› draft\n\nfooter"),
        );
        let show = |screen: &str| {
            entry
                .run
                .activity
                .lock()
                .expect("activity mutex")
                .set_for_test(AgentKind::Codex, 8, QUIET_SAMPLES_BEFORE_IDLE, Some(screen));
        };
        assert_eq!(session_status(&on(&entry, &live)).0, SessionStatus::Running);

        show(
            "  $ sleep 20\n› 1. Yes, proceed (y)\n  2. No (esc)\n  Press enter to confirm or esc to cancel",
        );
        assert_eq!(session_status(&on(&entry, &live)).0, SessionStatus::Waiting);

        show("Working (4s • esc to interrupt)\n\n› draft\n\nfooter");
        assert_eq!(
            session_status(&on(&entry, &live)).0,
            SessionStatus::Running,
            "once the pending question is gone, the retained work hint resumes winning over idle"
        );
    }

    /// The classification precedence PLAN_M3.md items 2 and 3 define, in
    /// one place: what the terminal evidence says, what the durable record says,
    /// and which wins where. Table-driven because the RELATIONSHIPS are
    /// the contract — each case in isolation looks obvious, and only side
    /// by side do the two inversions stand out (a live terminal beating a
    /// recorded outcome, and a recorded outcome beating "no terminal found").
    #[farhelm_testtrace::test]
    async fn classification_precedence_between_live_probing_and_the_recorded_outcome() {
        let live = terminal_in(false, None);
        let dead = terminal_in(true, Some(3));
        let empty = gone_terminal();

        // A live terminal outranks a stale record: what can still be observed
        // is never overridden by what was once written down. (The entry
        // has never been sampled, so the live answer is the unwatched
        // default — which of the three live statuses it is has its own
        // tests below.)
        assert_eq!(
            session_status(&on(
                &entry_with(Some(a_terminal()), LastOutcome::Launching),
                &live
            )),
            (SessionStatus::Running, None)
        );

        // A dead terminal's own code is the answer, and the record supplies
        // the annotation the terminal cannot know.
        assert_eq!(
            session_status(&on(
                &entry_with(
                    Some(a_terminal()),
                    LastOutcome::Exited {
                        exit_code: None,
                        annotation: Some("stopped by user".to_string()),
                    }
                ),
                &dead
            )),
            (
                SessionStatus::Exited { exit_code: Some(3) },
                Some("stopped by user".to_string())
            )
        );

        // A dead terminal left over from the previous run does not establish
        // that an ambiguous restart ever started; live status must agree
        // with reload instead of attributing the old exit.
        assert_eq!(
            session_status(&on(
                &entry_with(Some(a_terminal()), LastOutcome::Launching),
                &dead
            )),
            (SessionStatus::Unknown, None)
        );

        // No terminal to ask: the record answers, and interrupted is NOT
        // flattened into exited-unknown — the whole point of the state.
        assert_eq!(
            session_status(&on(&entry_with(None, LastOutcome::Interrupted), &empty)),
            (SessionStatus::Interrupted, None)
        );
        assert_eq!(
            session_status(&on(
                &entry_with(
                    None,
                    LastOutcome::Exited {
                        exit_code: Some(7),
                        annotation: Some("stopped by user".to_string()),
                    }
                ),
                &empty
            )),
            (
                SessionStatus::Exited { exit_code: Some(7) },
                Some("stopped by user".to_string())
            ),
            "a code and annotation witnessed before the terminal vanished are retained \
             knowledge, not a guess"
        );

        // Nothing observed and nothing recorded: M2's honest fallback.
        assert_eq!(
            session_status(&on(&entry_with(None, LastOutcome::Running), &empty)),
            (SessionStatus::Exited { exit_code: None }, None)
        );

        // The seam PLAN_M3.md item 3 slots into: a recorded error outranks
        // every inference, including a terminal its host calls alive.
        assert_eq!(
            session_status(&on(
                &entry_with(
                    Some(a_terminal()),
                    LastOutcome::Error {
                        detail: "Permission denied".to_string()
                    }
                ),
                &live
            )),
            (
                SessionStatus::Error {
                    failed_run: None,
                    detail: "Permission denied".to_string(),
                    agent_ended: false,
                },
                None
            )
        );
    }

    /// Observations offer the store new information about a run. An
    /// ambiguous launch stays unsettled even with a dead terminal, whose
    /// evidence may belong to a previous run. An interrupted outcome is
    /// already settled.
    ///
    /// A completed Stop can record an exit before its code is available.
    /// The synthetic evidence checks that a later observation can fill in
    /// that missing code and that a known code survives an incomplete reading.
    #[farhelm_testtrace::test]
    fn observations_offered_to_the_store_cover_silence_and_enrichment() {
        let dead_with_code = OwnedTerminal {
            dead: true,
            exit_code: Some(3),
        };
        let dead_without_code = OwnedTerminal {
            dead: true,
            exit_code: None,
        };
        let alive = OwnedTerminal {
            dead: false,
            exit_code: None,
        };

        assert_eq!(observation(&LastOutcome::Running, Some(alive)), None);
        assert_eq!(
            observation(&LastOutcome::Running, Some(dead_with_code)),
            Some(Transition::ObservedExit {
                stopped_before_start: false,
                exit_code: Some(3)
            })
        );
        assert_eq!(
            observation(&LastOutcome::Launching, Some(dead_with_code)),
            None,
            "a dead terminal during an ambiguous launch cannot establish that the new run exited"
        );
        assert_eq!(
            observation(&LastOutcome::Running, None),
            Some(Transition::ObservedExit {
                stopped_before_start: false,
                exit_code: None
            })
        );
        assert_eq!(
            observation(&LastOutcome::StopRequested, None),
            Some(Transition::ObservedExit {
                stopped_before_start: false,
                exit_code: None
            }),
            "a stop whose terminal vanished still ended; the store decides it was the stop"
        );
        assert_eq!(
            observation(&LastOutcome::Launching, None),
            None,
            "a launch with no side effects has not been shown to have run"
        );
        assert_eq!(
            observation(&LastOutcome::Interrupted, None),
            None,
            "a reboot is never re-observed into something poorer"
        );
        assert_eq!(
            observation(
                &LastOutcome::Exited {
                    exit_code: None,
                    annotation: None
                },
                Some(dead_with_code)
            ),
            Some(Transition::ObservedExit {
                stopped_before_start: false,
                exit_code: Some(3)
            }),
            "a code that only now arrived must still reach the record"
        );
        assert_eq!(
            observation(
                &LastOutcome::Exited {
                    exit_code: Some(3),
                    annotation: None
                },
                Some(dead_without_code)
            ),
            None,
            "a known code is never re-offered to be replaced by a missing one"
        );
    }

    /// The decay rule at both sides of its boundary, counted in the
    /// session's own samples.
    ///
    /// Table-driven for the same reason the precedence test above is: each
    /// case alone looks arbitrary, and it is the RELATIONSHIPS that are the
    /// contract — that the threshold is inclusive, that one silent look
    /// short of it is still `Running`, and that "not watched yet" and
    /// "watched and still" are opposite answers.
    #[farhelm_testtrace::test]
    async fn the_quiet_sample_threshold_decides_running_from_idle_at_both_edges() {
        let live = terminal_in(false, None);

        let one_short = entry_sampled(
            AgentKind::Generic,
            40,
            QUIET_SAMPLES_BEFORE_IDLE - 1,
            Some("working"),
        );
        assert_eq!(
            session_status(&on(&one_short, &live)).0,
            SessionStatus::Running,
            "a screen can repeat for a sample or two while an agent works"
        );

        let exactly_at = entry_sampled(
            AgentKind::Generic,
            40,
            QUIET_SAMPLES_BEFORE_IDLE,
            Some("working"),
        );
        assert_eq!(
            session_status(&on(&exactly_at, &live)).0,
            SessionStatus::Idle,
            "the threshold is inclusive: the Nth silent look is the one that decides"
        );

        let long_quiet = entry_sampled(AgentKind::Generic, 4_000, 3_999, Some("a shell prompt"));
        assert_eq!(
            session_status(&on(&long_quiet, &live)).0,
            SessionStatus::Idle
        );
    }

    /// The bug this classifier's shape exists to prevent: a busy session on
    /// a crowded host must not decay just because the sampler gets around
    /// to it less often.
    ///
    /// With more live sessions than `SAMPLE_TAIL_BUDGET`, a session is
    /// sampled once every `ceil(live / budget)` ticks — at 49 live sessions
    /// that is every 8 seconds at the production cadence, which is past any
    /// wall-clock window a reviewer would call reasonable. A clock-based
    /// classifier therefore reports a continuously-changing terminal as `Idle`
    /// purely because the HOST is busy, and the user watching that column
    /// sees their fleet go idle as it grows.
    ///
    /// Expressed as a pure classifier case because that is where the
    /// property lives: no elapsed time appears anywhere below, which is
    /// exactly the point — the same cell means the same thing at any
    /// cadence, so there is nothing for a population to change. The
    /// matching end-to-end case lives beside the sampler in `ticker`.
    #[farhelm_testtrace::test]
    async fn a_session_that_changes_at_every_sample_stays_running_at_any_cadence() {
        let live = terminal_in(false, None);
        // Sampled hundreds of times over an arbitrarily long life, and
        // never once found unchanged: the shape of a terminal that is printing
        // whenever anybody looks at it, however rarely that is.
        let rarely_sampled = entry_sampled(AgentKind::Generic, 500, 0, Some("tick 500"));
        assert_eq!(
            session_status(&on(&rarely_sampled, &live)).0,
            SessionStatus::Running,
            "a terminal that changed at every one of its own samples is working, whatever the \
             interval between them was"
        );
    }

    /// A session nothing has sampled twice yet is `Running`, not `Idle`.
    ///
    /// This is the documented pre-first-sample state for a NEW launch. A
    /// reloaded entry carries a separate provisional marker and keeps the
    /// helm's last answer until this process has evidence. Painting every
    /// fresh launch idle before its first comparison would still make the
    /// column systematically wrong.
    ///
    /// Both sub-two counts are pinned, because they are different facts:
    /// zero means the ticker has not reached this session, one means it
    /// has but has nothing to compare against yet.
    #[farhelm_testtrace::test]
    async fn a_session_that_has_not_been_watched_twice_is_running_rather_than_idle() {
        let live = terminal_in(false, None);
        for samples in [0, 1] {
            let entry = entry_sampled(AgentKind::Generic, samples, 0, None);
            assert_eq!(
                session_status(&on(&entry, &live)).0,
                SessionStatus::Running,
                "an unwatched live session is one that just launched, not one at rest \
                 ({samples} samples)"
            );
        }
    }

    /// A reloaded terminal must not erase the helm's previous idle or waiting
    /// answer with `Running` before this supervisor has seen its screen.
    /// A changed screen and a settled quiet screen each end that gap, while
    /// a dead terminal uses the lifecycle result immediately.
    #[farhelm_testtrace::test]
    async fn a_reloaded_live_terminal_waits_for_status_evidence() {
        let live = terminal_in(false, None);
        let mut entry = entry_with(Some(a_terminal()), LastOutcome::Running);
        entry.run.activity = ActivitySample::reloaded();
        assert_eq!(session_status(&on(&entry, &live)).0, SessionStatus::Unknown);

        {
            let mut activity = entry.run.activity.lock().expect("activity mutex");
            activity.observe("unchanged".to_string());
            activity.observe("unchanged".to_string());
        }
        assert_eq!(session_status(&on(&entry, &live)).0, SessionStatus::Unknown);

        entry
            .run
            .activity
            .lock()
            .expect("activity mutex")
            .observe("changed".to_string());
        assert_eq!(session_status(&on(&entry, &live)).0, SessionStatus::Running);

        let mut quiet = entry_with(Some(a_terminal()), LastOutcome::Running);
        quiet.run.activity = ActivitySample::reloaded();
        for _ in 0..=QUIET_SAMPLES_BEFORE_IDLE {
            quiet
                .run
                .activity
                .lock()
                .expect("activity mutex")
                .observe("still".to_string());
        }
        assert_eq!(session_status(&on(&quiet, &live)).0, SessionStatus::Idle);

        let waiting = entry_sampled(AgentKind::Claude, 1, 0, Some(CLAUDE_APPROVAL_TAIL));
        waiting
            .run
            .activity
            .lock()
            .expect("activity mutex")
            .startup_provisional = true;
        assert_eq!(
            session_status(&on(&waiting, &live)).0,
            SessionStatus::Waiting
        );

        let dead = terminal_in(true, Some(7));
        assert_eq!(
            session_status(&on(&entry, &dead)).0,
            SessionStatus::Exited { exit_code: Some(7) }
        );
    }

    /// Screen reading is actually WIRED: an integrated session whose sampled
    /// tail carries its agent's approval prompt classifies `Waiting`, and
    /// the same tail on a session with no integration does not.
    ///
    /// The negative half is what makes this a wiring test rather than a
    /// duplicate of `agent_kind`'s own recognition tests: it pins that the
    /// per-kind knowledge is reached THROUGH the snapshot, so a generic
    /// session cannot accidentally inherit another agent's heuristics.
    #[farhelm_testtrace::test]
    async fn an_integrated_sessions_prompt_screen_reads_waiting() {
        let live = terminal_in(false, None);
        // Quiet by the baseline rule — a pending approval is exactly the
        // case where nothing is being printed — so the `Waiting` below can
        // only have come from the screen reader.
        let claude = entry_sampled(AgentKind::Claude, 9, 5, Some(CLAUDE_APPROVAL_TAIL));
        assert_eq!(
            session_status(&on(&claude, &live)).0,
            SessionStatus::Waiting
        );

        let generic = entry_sampled(AgentKind::Generic, 9, 5, Some(CLAUDE_APPROVAL_TAIL));
        assert_eq!(
            session_status(&on(&generic, &live)).0,
            SessionStatus::Idle,
            "a session with no integration keeps the generic baseline, whatever its screen says"
        );

        // And an integrated session that is merely working is left alone.
        let busy = entry_sampled(
            AgentKind::Claude,
            9,
            0,
            Some("⏺ Reading src/main.rs (120 lines)"),
        );
        assert_eq!(session_status(&on(&busy, &live)).0, SessionStatus::Running);
    }

    /// Why: a directly integrated agent's runtime can say why its agent
    /// failed (its protocol closed, its session never opened) in the
    /// agent's own words, which explains an exit better than the exit does;
    /// but a recorded launch error is the launch's own fact and stays first
    /// (R-BDDCN, R-N0Z5E). Everything else the runtime reports must take
    /// the ordinary precedence, or a direct session would read differently
    /// from a terminal one with the same evidence.
    ///
    /// Specified: the runtime's failure report is the status over a
    /// recorded exit and over the runtime's own witnessed exit; a recorded
    /// launch error is the status over the runtime's failure report; with
    /// no failure report, a witnessed exit reads as that exit.
    #[farhelm_testtrace::test]
    async fn a_direct_agents_failure_report_ranks_below_a_launch_error_and_above_an_exit() {
        use crate::direct_agent::checkpoint::ExitV1;
        use crate::direct_agent::driver::DriverPhase;
        use crate::direct_agent::runtime::{CoreStatus, Link};
        use crate::direct_agent::{DirectAgentHandle, DirectStatus};

        let direct = |error: Option<&str>| {
            DirectAgentHandle::reporting(DirectStatus {
                link: Link::Connected,
                core: Some(CoreStatus {
                    run_id: None,
                    phase: DriverPhase::Ready,
                    turn: None,
                    compacting: false,
                    waiting: false,
                    exit: Some(ExitV1 {
                        code: Some(3),
                        signal: None,
                    }),
                    error: error.map(str::to_string),
                    last_activity_ms: 0,
                    conversation: None,
                    yolo_latched: false,
                    permission_summary: None,
                    ended_before_opening: false,
                    restart_settling: false,
                    has_background_work: false,
                    background_work_unknown: false,
                }),
                refused_before: false,
            })
        };
        let with = |recorded: LastOutcome, error: Option<&str>| {
            let mut entry = entry_with(None, recorded);
            entry.direct = Some(direct(error));
            entry
        };
        let exited = LastOutcome::Exited {
            exit_code: Some(3),
            annotation: None,
        };

        assert_eq!(
            session_status(&with(exited.clone(), Some("the agent closed its output"))),
            (
                SessionStatus::Error {
                    failed_run: None,
                    detail: "the agent closed its output".to_string(),
                    agent_ended: false,
                },
                None
            ),
            "the runtime's failure report outranks a recorded and a witnessed exit"
        );
        assert_eq!(
            session_status(&with(
                LastOutcome::Error {
                    detail: "the launch failed".to_string()
                },
                Some("the agent closed its output")
            )),
            (
                SessionStatus::Error {
                    failed_run: None,
                    detail: "the launch failed".to_string(),
                    agent_ended: false,
                },
                None
            ),
            "a recorded launch error outranks the runtime's failure report"
        );
        assert_eq!(
            session_status(&with(LastOutcome::Running, None)).0,
            SessionStatus::Exited { exit_code: Some(3) },
            "without a failure report the witnessed exit takes the ordinary precedence"
        );
    }

    /// Why: `agent_ended` on a directly integrated agent's Error is what
    /// lets the app and the helm treat a stopped failed agent as ended
    /// (Delete and Replace stop asking, Uninstall stops refusing), so it must
    /// never say so for an agent that may still run. An Error comes from
    /// three places (the runtime's own report, the durable record, a cached
    /// launch error), and each has to take its flag from the same evidence
    /// or one run could list ended through one of them and alive through
    /// another (R-CF6Z6, R-1PMHJ, R-BQ832).
    ///
    /// Specified, for a directly integrated agent: the runtime's report says
    /// the agent ended only once the runtime witnessed its exit on a host it
    /// still trusts, not while it runs, not when the host was refused for
    /// good after the exit or the runtime closed; a durable Error says so
    /// when the runtime finds the host gone, not while the host is unread or
    /// refused for good (even for a launch that failed before its host), and,
    /// with no runtime and no terminal, only for a launch proven to have left
    /// no host; a cached launch error follows the same no-runtime rule. A
    /// terminal agent's Error never says so, whatever the evidence.
    #[farhelm_testtrace::test]
    async fn a_direct_errors_agent_ended_needs_authoritative_exit_evidence() {
        use crate::direct_agent::checkpoint::ExitV1;
        use crate::direct_agent::driver::DriverPhase;
        use crate::direct_agent::runtime::{CoreStatus, Link, Stopped};
        use crate::direct_agent::{DirectAgentHandle, DirectStatus};

        let core = |exited: bool, error: Option<&str>| CoreStatus {
            run_id: None,
            phase: DriverPhase::Ready,
            turn: None,
            compacting: false,
            waiting: false,
            exit: exited.then_some(ExitV1 {
                code: Some(1),
                signal: None,
            }),
            error: error.map(str::to_string),
            last_activity_ms: 0,
            conversation: None,
            yolo_latched: false,
            permission_summary: None,
            ended_before_opening: false,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
        };
        let refused = || Link::Unavailable {
            retry_refusal: None,
            reason: "the host cannot be used".into(),
            stopped: Some(Stopped::Unusable),
            run_id: None,
        };
        let entry = |kind: AgentKind,
                     recorded: LastOutcome,
                     runtime: Option<(Link, Option<CoreStatus>)>,
                     failed_before_host: bool| {
            let mut entry = entry_with(None, recorded);
            entry.info.agent_kind = kind;
            entry.run.failed_before_host = failed_before_host;
            entry.direct = runtime.map(|(link, core)| {
                DirectAgentHandle::reporting(DirectStatus {
                    link,
                    core,
                    refused_before: false,
                })
            });
            entry
        };
        let ended = |entry: &SessionEntry, what: &str| match entry_info(entry).status {
            SessionStatus::Error { agent_ended, .. } => agent_ended,
            other => panic!("the premise: {what} lists an Error, got {other:?}"),
        };
        let direct = AgentKind::AntigravityAcp;
        let report = Some("the agent closed its output");
        let recorded = || LastOutcome::Error {
            detail: "the launch failed".into(),
        };

        // The runtime's own failure report.
        let running = entry(
            direct,
            LastOutcome::Running,
            Some((Link::Connected, Some(core(false, report)))),
            false,
        );
        assert!(!ended(&running, "a failed agent still running"));
        // A missing tab listing cannot settle a failed chat's lifetime.
        // Keep the failure visible until an exit is actually witnessed.
        running
            .session
            .unread_tabs
            .store(true, std::sync::atomic::Ordering::Release);
        assert!(!ended(&running, "a failed live agent with unchecked tabs"));
        let exited = entry(
            direct,
            LastOutcome::Running,
            Some((Link::Connected, Some(core(true, report)))),
            false,
        );
        assert!(ended(&exited, "a failed agent whose exit the runtime saw"));
        exited
            .session
            .unread_tabs
            .store(true, std::sync::atomic::Ordering::Release);
        assert!(entry_info(&exited).unknown_authoritative);
        let exited_then_refused = entry(
            direct,
            LastOutcome::Running,
            Some((refused(), Some(core(true, report)))),
            false,
        );
        assert!(!ended(
            &exited_then_refused,
            "a witnessed exit on a host refused for good"
        ));
        let exited_then_closed = entry(
            direct,
            LastOutcome::Running,
            Some((Link::Closed { refused: false }, Some(core(true, report)))),
            false,
        );
        assert!(!ended(
            &exited_then_closed,
            "a witnessed exit left in a closed runtime"
        ));

        // The durable record, read through the runtime's answer.
        let gone = entry(direct, recorded(), Some((Link::Gone, None)), false);
        assert!(ended(&gone, "a recorded error whose host is gone"));
        let unread = entry(direct, recorded(), Some((Link::Connecting, None)), false);
        assert!(!ended(
            &unread,
            "a recorded error whose host is still unread"
        ));
        let refused_host = entry(direct, recorded(), Some((refused(), None)), true);
        assert!(!ended(
            &refused_host,
            "a recorded error whose host was refused for good"
        ));

        // No runtime: only the stored row's proof counts.
        let before_host = entry(direct, recorded(), None, true);
        assert!(ended(&before_host, "a launch that failed before its host"));
        let unproven = entry(direct, recorded(), None, false);
        assert!(!ended(
            &unproven,
            "a recorded error with no runtime and no proof"
        ));

        // A cached launch error follows the same rule.
        for failed_before_host in [true, false] {
            let cached = entry(direct, LastOutcome::Running, None, failed_before_host);
            *cached.run.launch_error.lock().expect("launch-error mutex") =
                Some(super::super::launch_artifacts::LaunchError {
                    detail: "checkout preparation failed".into(),
                    inferred: false,
                });
            assert_eq!(
                ended(&cached, "a cached launch error"),
                failed_before_host,
                "a cached launch error, failed before its host: {failed_before_host}"
            );
        }

        // A terminal agent's Error never claims it.
        let terminal = entry(
            AgentKind::Claude,
            recorded(),
            Some((Link::Gone, None)),
            true,
        );
        assert!(!ended(&terminal, "a terminal agent's recorded error"));
    }

    /// Why: once its runtime refuses a direct agent's host for good, Stop,
    /// Restart and a Delete that needs the agent ended all refuse the
    /// session, because an agent may still run there. A row that kept
    /// showing `Exited` offered exactly that Delete, with no way to agree to
    /// end a running agent, so the session could not be deleted; Uninstall
    /// meanwhile counted the agent as ended. The row must read Unknown over
    /// everything it remembers, and say that this Unknown is final, or the
    /// helm keeps the `Exited` it had cached (R-BDDCN, R-PR742).
    ///
    /// Specified, for a refused runtime and for one closed after it refused:
    /// - whatever the record holds (running, a pending Stop, an exit with its
    ///   code and annotation, or a reboot's Interrupted), and whether or not
    ///   the runtime witnessed an exit, the row is Unknown, marked
    ///   authoritative, with no annotation, and not known ended; so is one
    ///   whose only report is the early end a user's Stop explains;
    /// - a durable, runtime-reported or cached launch error still lists as
    ///   that Error, without the mark and without claiming the agent ended.
    ///
    /// A runtime that has not refused its host marks nothing; what it lists
    /// is `a_recorded_exit_waits_for_an_open_runtime_to_read_its_host`.
    #[farhelm_testtrace::test]
    fn a_host_refused_for_good_lists_as_an_authoritative_unknown() {
        use crate::direct_agent::checkpoint::ExitV1;
        use crate::direct_agent::driver::DriverPhase;
        use crate::direct_agent::runtime::{CoreStatus, Link, Stopped};
        use crate::direct_agent::{DirectAgentHandle, DirectStatus};

        let core = |exited: bool, error: Option<&str>, ended_before_opening: bool| CoreStatus {
            run_id: None,
            phase: DriverPhase::Ready,
            turn: None,
            compacting: false,
            waiting: false,
            exit: exited.then_some(ExitV1 {
                code: Some(3),
                signal: None,
            }),
            error: error.map(str::to_string),
            last_activity_ms: 0,
            conversation: None,
            yolo_latched: false,
            permission_summary: None,
            ended_before_opening,
            restart_settling: false,
            has_background_work: false,
            background_work_unknown: false,
        };
        let entry = |recorded: LastOutcome, link: &Link, core: Option<CoreStatus>| {
            let mut entry = entry_with(None, recorded);
            entry.info.agent_kind = AgentKind::AntigravityAcp;
            entry.direct = Some(DirectAgentHandle::reporting(DirectStatus {
                link: link.clone(),
                core,
                refused_before: false,
            }));
            entry
        };
        let stopped = LastOutcome::Exited {
            exit_code: Some(0),
            annotation: Some("stopped by user".to_string()),
        };
        let refusals = [
            Link::Unavailable {
                retry_refusal: None,
                reason: "the host cannot be used".into(),
                stopped: Some(Stopped::Unusable),
                run_id: None,
            },
            Link::Closed { refused: true },
        ];
        for link in &refusals {
            for recorded in [
                LastOutcome::Launching,
                LastOutcome::Running,
                LastOutcome::StopRequested,
                LastOutcome::Exited {
                    exit_code: Some(3),
                    annotation: None,
                },
                stopped.clone(),
                LastOutcome::Interrupted,
            ] {
                for core in [
                    None,
                    Some(core(false, None, false)),
                    Some(core(true, None, false)),
                ] {
                    let what = format!("{recorded:?} with {core:?} on {link:?}");
                    let shown = entry_info(&entry(recorded.clone(), link, core));
                    assert_eq!(shown.status, SessionStatus::Unknown, "{what}");
                    assert!(shown.unknown_authoritative, "{what}");
                    assert_eq!(shown.annotation, None, "{what}");
                    assert!(!shown.agent_known_ended(), "{what}");
                }
            }
            let early_end = Some(core(true, Some("ended before it opened"), true));
            let shown = entry_info(&entry(stopped.clone(), link, early_end));
            assert_eq!(shown.status, SessionStatus::Unknown, "{link:?}");
            assert!(shown.unknown_authoritative, "{link:?}");

            let durable = entry(
                LastOutcome::Error {
                    detail: "the launch failed".into(),
                },
                link,
                None,
            );
            let reported = entry(
                LastOutcome::Running,
                link,
                Some(core(true, Some("the agent closed its output"), false)),
            );
            let cached = entry(LastOutcome::Running, link, None);
            *cached.run.launch_error.lock().expect("launch-error mutex") =
                Some(super::super::launch_artifacts::LaunchError {
                    detail: "checkout preparation failed".into(),
                    inferred: false,
                });
            for (what, failed) in [
                ("durable", durable),
                ("reported by the runtime", reported),
                ("cached", cached),
            ] {
                let shown = entry_info(&failed);
                assert!(
                    matches!(
                        shown.status,
                        SessionStatus::Error {
                            agent_ended: false,
                            ..
                        }
                    ),
                    "an error {what} on {link:?}: {:?}",
                    shown.status
                );
                assert!(!shown.unknown_authoritative, "an error {what} on {link:?}");
            }
        }
    }

    /// Why: after a supervisor restart nobody has looked at an exited direct
    /// agent's host yet, and an earlier refusal of that host is forgotten.
    /// The session read `Exited` all the same, so an Uninstall could remove
    /// Farhelm from under a process nobody had checked (R-N0Z5E, R-K8PV2).
    ///
    /// Specified, for a session stopped by the user: while its runtime is
    /// open and cannot tell whether the agent runs, it lists as a
    /// provisional Unknown that still carries "stopped by user", which the
    /// helm needs for the exit it keeps showing. It lists as Exited once the
    /// host is found gone, when the runtime itself witnessed the exit, and
    /// behind a closed runtime, which looks no further. An interruption shows
    /// on every link without a witnessed exit, and an exit from before a
    /// reboot on every link at all: the reboot ended the process, and the
    /// advice Uninstall gives ("reboot this host") has to work. A session
    /// last recorded as running reads Unknown until the same evidence says
    /// that it ended.
    #[farhelm_testtrace::test]
    fn a_recorded_exit_waits_for_an_open_runtime_to_read_its_host() {
        use crate::direct_agent::checkpoint::ExitV1;
        use crate::direct_agent::driver::DriverPhase;
        use crate::direct_agent::runtime::{CoreStatus, Link};
        use crate::direct_agent::{DirectAgentHandle, DirectStatus};

        let core = |exited: bool| {
            Some(CoreStatus {
                run_id: None,
                phase: DriverPhase::Ready,
                turn: None,
                compacting: false,
                waiting: false,
                exit: exited.then_some(ExitV1 {
                    code: Some(0),
                    signal: None,
                }),
                error: None,
                last_activity_ms: 0,
                conversation: None,
                yolo_latched: false,
                permission_summary: None,
                ended_before_opening: false,
                restart_settling: false,
                has_background_work: false,
                background_work_unknown: false,
            })
        };
        let retrying = Link::Unavailable {
            retry_refusal: None,
            reason: "the connection was lost".into(),
            stopped: None,
            run_id: None,
        };
        // A backup's exit belongs to the old launch. Once the new one
        // reports, its own cached state can survive a disconnect. Absence
        // settles the question even if no state ever arrived.
        for (link, core, expected, authoritative) in [
            (retrying.clone(), None, SessionStatus::Unknown, true),
            (retrying.clone(), core(false), SessionStatus::Unknown, false),
            (
                Link::Gone,
                None,
                SessionStatus::Exited { exit_code: None },
                false,
            ),
        ] {
            let mut entry = entry_with(None, LastOutcome::Running);
            entry.run.recovery = crate::service::core::LaunchRecovery::AwaitingFirstState;
            entry.info.agent_kind = AgentKind::AntigravityAcp;
            entry.direct = Some(DirectAgentHandle::reporting(DirectStatus {
                link,
                core,
                refused_before: false,
            }));
            let shown = entry_info(&entry);
            assert_eq!(shown.status, expected);
            assert_eq!(shown.unknown_authoritative, authoritative);
        }
        // Missing tabs alone say nothing about a running chat's state.
        let mut kept = entry_with(None, LastOutcome::Running);
        kept.info.agent_kind = AgentKind::AntigravityAcp;
        kept.session
            .unread_tabs
            .store(true, std::sync::atomic::Ordering::Release);
        kept.direct = Some(DirectAgentHandle::reporting(DirectStatus {
            link: retrying.clone(),
            core: None,
            refused_before: false,
        }));
        assert!(entry_info(&kept).has_provisional_unknown_status());
        let closed = Link::Closed { refused: false };
        let exited = SessionStatus::Exited { exit_code: Some(0) };
        for (link, core, expected, running) in [
            (
                Link::Connecting,
                None,
                SessionStatus::Unknown,
                SessionStatus::Unknown,
            ),
            (
                Link::Connected,
                None,
                SessionStatus::Unknown,
                SessionStatus::Unknown,
            ),
            (
                retrying.clone(),
                None,
                SessionStatus::Unknown,
                SessionStatus::Unknown,
            ),
            (
                retrying.clone(),
                core(false),
                SessionStatus::Unknown,
                SessionStatus::Unknown,
            ),
            (retrying, core(true), exited.clone(), exited.clone()),
            (Link::Connected, core(true), exited.clone(), exited.clone()),
            (closed, None, exited.clone(), SessionStatus::Unknown),
            (
                Link::Gone,
                None,
                exited.clone(),
                SessionStatus::Exited { exit_code: None },
            ),
        ] {
            let shown_after = |rebooted: bool, recorded: LastOutcome| {
                let mut entry = entry_with(None, recorded);
                entry.info.agent_kind = AgentKind::AntigravityAcp;
                entry.run.launch_boot_ended = rebooted;
                entry.direct = Some(DirectAgentHandle::reporting(DirectStatus {
                    link: link.clone(),
                    core: core.clone(),
                    refused_before: false,
                }));
                entry_info(&entry)
            };
            let shown = |recorded: LastOutcome| shown_after(false, recorded);
            let what = format!("{link:?} with {core:?}");
            let stop = LastOutcome::Exited {
                exit_code: Some(0),
                annotation: Some("stopped by user".to_string()),
            };
            assert_eq!(shown_after(true, stop.clone()).status, exited, "{what}");
            let stopped = shown(stop);
            assert_eq!(stopped.status, expected, "{what}");
            assert_eq!(
                stopped.annotation.as_deref(),
                Some("stopped by user"),
                "{what}"
            );
            assert!(!stopped.unknown_authoritative, "{what}");
            assert_eq!(stopped.agent_known_ended(), expected == exited, "{what}");
            let unsettled = shown(LastOutcome::Running);
            assert_eq!(unsettled.status, running, "{what}");
            assert!(!unsettled.unknown_authoritative, "{what}");
            if !core.as_ref().is_some_and(|core| core.exit.is_some()) {
                assert_eq!(
                    shown(LastOutcome::Interrupted).status,
                    SessionStatus::Interrupted,
                    "{what}"
                );
            }
        }
    }

    /// Why: everything that asks whether an agent still runs reads this
    /// evidence, and absence lets the observer record an exit or a launch
    /// failure. A direct agent's host can run with no runtime reading it, so
    /// a missing runtime alone must not count as absence (R-1PMHJ).
    ///
    /// Specified, with neither runtime nor terminal: a direct agent's
    /// evidence is unattributed, and absent only once its row proves that the
    /// launch left no host or that the machine has rebooted since it; a
    /// terminal agent's is absent either way. An Error on that row says the
    /// agent ended in exactly the cases where the evidence is absent, and the
    /// listing follows the same evidence: a row last recorded as running lists
    /// as Unknown while it is unattributed and as Exited once it is absent.
    #[farhelm_testtrace::test]
    async fn a_direct_agent_without_a_runtime_is_absent_only_with_proof_of_no_host() {
        let direct = AgentKind::AntigravityAcp;
        for (failed_before_host, launch_boot_ended) in
            [(false, false), (true, false), (false, true)]
        {
            let entry = |kind: AgentKind, recorded: LastOutcome| {
                let mut entry = entry_with(None, recorded);
                entry.info.agent_kind = kind;
                entry.run.failed_before_host = failed_before_host;
                entry.run.launch_boot_ended = launch_boot_ended;
                assert!(entry.direct.is_none() && entry.terminal.is_none());
                entry
            };
            let proven = failed_before_host || launch_boot_ended;
            assert_eq!(
                entry_evidence(&entry(direct, LastOutcome::Launching)),
                if proven {
                    TerminalEvidence::Absent
                } else {
                    TerminalEvidence::Unattributed
                }
            );
            assert_eq!(
                entry_evidence(&entry(AgentKind::Claude, LastOutcome::Launching)),
                TerminalEvidence::Absent
            );
            let failed = LastOutcome::Error {
                detail: "the launch failed".into(),
            };
            let shown = entry_info(&entry(direct, failed)).status;
            assert!(
                matches!(shown, SessionStatus::Error { agent_ended, .. } if agent_ended == proven),
                "{shown:?}"
            );
            let exited = SessionStatus::Exited { exit_code: None };
            let shown = |kind| entry_info(&entry(kind, LastOutcome::Running)).status;
            let expected = if proven {
                exited.clone()
            } else {
                SessionStatus::Unknown
            };
            assert_eq!(shown(direct), expected);
            assert_eq!(shown(AgentKind::Claude), exited);
        }
    }

    /// A user's Stop during a direct agent's startup lists as Exited with the
    /// stop's annotation, while a run that failed on its own keeps its Error.
    ///
    /// Why it matters: the runtime cannot see a Stop, so an agent the user ends
    /// while its protocol session is still opening (a login shell, a checkout
    /// being prepared, the handshake) gives the same report as an agent
    /// that died on its own, even after adoption from an older checkpoint.
    /// R-158VX says a session stopped before its agent finished starting is
    /// Exited with that annotation; listing it as an Error would blame the
    /// agent for the user's own Stop.
    ///
    /// Specified: with the early-end report (flagged by the runtime, and
    /// listed with a stderr excerpt after it), a pending Stop or an annotated
    /// exit lists as Exited (keeping the annotation), and a plain exit stays
    /// Error; any other report (a failed Restart's, say) stays Error even
    /// after a Stop. That the real runtime flags the report whatever it
    /// quotes is `runtime::tests::an_early_end_is_flagged_whatever_stderr_it_quotes`.
    #[tokio::test]
    async fn a_stop_during_a_direct_agents_startup_is_exited_not_its_early_end_error() {
        use crate::direct_agent::driver::DriverPhase;
        use crate::direct_agent::runtime::{CoreStatus, Link, tests::adopted_early_ends};
        use crate::direct_agent::{DirectAgentHandle, DirectStatus};

        let with = |recorded: LastOutcome, core: &CoreStatus| {
            let mut entry = entry_with(None, recorded);
            entry.direct = Some(DirectAgentHandle::reporting(DirectStatus {
                link: Link::Connected,
                core: Some(core.clone()),
                refused_before: false,
            }));
            entry
        };
        let stopped = LastOutcome::Exited {
            exit_code: None,
            annotation: Some("stopped by user".to_string()),
        };
        let reports = adopted_early_ends();
        for early_end in &reports {
            assert_eq!(
                session_status(&with(stopped.clone(), early_end)),
                (
                    SessionStatus::Exited { exit_code: None },
                    Some("stopped by user".to_string())
                ),
                "a Stop during startup is the user's ending, with its annotation"
            );
            assert!(
                matches!(
                    session_status(&with(LastOutcome::StopRequested, early_end)).0,
                    SessionStatus::Exited { .. }
                ),
                "a Stop still recording its outcome does not read as the agent's failure"
            );
            let plain = LastOutcome::Exited {
                exit_code: None,
                annotation: None,
            };
            assert_eq!(
                session_status(&with(plain, early_end)).0,
                SessionStatus::Error {
                    failed_run: None,
                    detail: early_end.error.clone().unwrap(),
                    agent_ended: false,
                },
                "an agent that ended on its own before opening is a failed start"
            );
        }
        let failed = "the agent could not continue conversation c-1";
        let report = CoreStatus {
            phase: DriverPhase::Failed(failed.into()),
            error: Some(failed.into()),
            ended_before_opening: false,
            ..reports[0].clone()
        };
        assert_eq!(
            session_status(&with(stopped, &report)).0,
            SessionStatus::Error {
                failed_run: None,
                detail: failed.to_string(),
                agent_ended: false,
            },
            "a run that had failed before the Stop keeps its own report"
        );
    }

    /// A stored waiting reading never outlives the terminal it was read
    /// from: a dead terminal reports its exit whatever the last screen
    /// showed.
    ///
    /// Why it matters: the last capture of an agent that exited mid-question
    /// still shows the question, and reporting a finished session as blocked
    /// on a human is the one wrong status that sends the user to answer
    /// nothing. Liveness is decided before any reading is consulted.
    #[farhelm_testtrace::test]
    async fn a_dead_terminal_is_never_reported_waiting_on_its_last_screen() {
        let entry = entry_sampled(AgentKind::Claude, 9, 5, Some(CLAUDE_APPROVAL_TAIL));
        assert_eq!(
            session_status(&on(&entry, &terminal_in(false, None))).0,
            SessionStatus::Waiting,
            "premise: the screen reads waiting while the terminal lives"
        );
        assert_eq!(
            session_status(&on(&entry, &terminal_in(true, Some(0)))).0,
            SessionStatus::Exited { exit_code: Some(0) }
        );
    }
}
