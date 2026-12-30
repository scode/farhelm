//! What a host row says about its host: the phase words beside the dot and their color, the hover on them, and the
//! detail lines under the row (the destination behind an alias, the evidence for the phase, and the remedy).
//!
//! Based on the old app's `hosts.rs` at reference commit `24bc0580` (`phase_display_label`,
//! `phase_class`, `too_new_title`, `state_detail`, `refresh_detail`, `state_remedy`, `host_row_lines`). The old
//! `Unrecognized` phase is not ported: the GUI decodes the helm's state into a closed type, and a state it cannot
//! decode breaks the channel instead of reaching a row.
//!
//! Everything a host or the helm reported (builds, identities, errors, the skew remedy, a twin's name) stays host text:
//! a detail line is a [`HostSentence`], with each host value isolated so its direction cannot reorder the app's
//! words around it. Builds, a connected host's identity and the destination use the monospace face.

use std::time::{SystemTime, UNIX_EPOCH};

use farhelm_proto::http::{LOCAL_SUPERVISOR_NOT_RUNNING, REMOTE_SUPERVISOR_STOPPED};
use farhelm_proto::ui_channel::{
    ConnectionFailure, ConnectionStage, HostStateView, HostView, RefreshView,
};
use farhelm_proto::{LifecycleDirection, TunnelState, TunnelView};
use gpui::SharedString;

use crate::environment_ui::{ProviderUi, cpu_count};
use crate::host_text::{HostSentence, HostText};
use crate::hosts::identity::display_name;
use crate::hosts::offers::{HostKind, runs_newer_version};
use crate::local_time::{self, Zone};

#[cfg(test)]
mod tests;

/// The build a host reports itself running: a connected host's, or the one a skewed host gave at the handshake. `None`
/// in every other phase, where nothing the host said is current. The host settings' header and the host menu's header
/// both show it, so they cannot disagree on which phases count.
pub(crate) fn reported_build(state: &HostStateView) -> Option<&str> {
    match state {
        HostStateView::Connected { build_version, .. } => Some(build_version),
        HostStateView::VersionSkew { peer_build, .. } => Some(peer_build),
        _ => None,
    }
}

/// Only the ordinary connection ladder takes the missing-machine remedy (R-08DR0).
/// A stopped machine also reports NotRunning. Use the positive provider answer from
/// this push, even if the last attempt's diagnostic or the connection phase hasn't changed.
pub(crate) fn missing_environment(host: &HostView) -> Option<ProviderUi> {
    if !host.environment.as_ref()?.confirmed_missing {
        return None;
    }
    match host.state {
        HostStateView::Connecting {
            stage: ConnectionStage::WaitingForSignIn,
            ..
        } => None,
        HostStateView::Connecting { .. } | HostStateView::Unreachable { .. } => {
            HostKind::of(host).provider().map(ProviderUi)
        }
        _ => None,
    }
}

/// The helm established both that Farhelm isn't running and that Update accepts this entry.
/// A previous attempt's error can still be visible while Connecting. Only the settled cause counts.
pub(crate) fn remote_supervisor_stopped(state: &HostStateView) -> bool {
    matches!(state, HostStateView::Unreachable { cause, .. } if cause == REMOTE_SUPERVISOR_STOPPED)
}

/// Reopening the app can start its own supervisor. Only the settled cause warrants that advice.
pub(crate) fn local_supervisor_stopped(state: &HostStateView) -> bool {
    matches!(state, HostStateView::Unreachable { cause, .. } if cause == LOCAL_SUPERVISOR_NOT_RUNNING)
}

/// Neither kind of background probe can start a supervisor. Both need the user's attention.
pub(crate) fn supervisor_stopped(state: &HostStateView) -> bool {
    local_supervisor_stopped(state) || remote_supervisor_stopped(state)
}

/// Keep the connection phase visible without suggesting that a retry can bring the machine back.
pub(crate) fn host_words(host: &HostView) -> &'static str {
    if matches!(host.state, HostStateView::Unreachable { .. })
        && missing_environment(host).is_some()
    {
        "Unreachable"
    } else {
        words(&host.state)
    }
}

/// The phase words without provider evidence. A host running a newer Farhelm reads "Too new"
/// whatever its phase (connected or refused at the handshake), before its own words.
pub(crate) fn words(state: &HostStateView) -> &'static str {
    if runs_newer_version(state) {
        return "Too new";
    }
    match state {
        HostStateView::Connecting {
            stage: ConnectionStage::WaitingForSignIn,
            ..
        } => "Waiting for sign-in",
        HostStateView::SignInNeeded => "Sign-in needed",
        HostStateView::Connecting { .. } => "Connecting",
        HostStateView::Unreachable { .. } if supervisor_stopped(state) => "Farhelm not running",
        HostStateView::Unreachable { .. } => "Unreachable, retrying",
        HostStateView::Connected {
            old_version: true, ..
        } => "Old version",
        HostStateView::Connected { .. } => "Connected",
        HostStateView::VersionSkew { .. } => "Needs update",
        HostStateView::IdentityMismatch { .. } => "Identity mismatch",
        HostStateView::OwnedElsewhere { .. } => "Managed by another Farhelm",
        HostStateView::IdentityUnverified { .. } => "Identity unverified",
        HostStateView::Duplicate { .. } => "Duplicate",
        HostStateView::EnvironmentChanging { starting: true, .. } => "Starting…",
        HostStateView::EnvironmentChanging { direction, .. } => changing_words(*direction),
        HostStateView::Suspended { .. } => "Suspended",
        HostStateView::Stopped { .. } => "Stopped",
        HostStateView::Retired { .. } => "Disconnected",
        HostStateView::Deleting { failure: None } => "Deleting…",
        HostStateView::Deleting { failure: Some(_) } => "Delete failed",
    }
}

/// What a sandbox or container says while its provider changes it in `direction`: "Suspending…" or "Resuming…". The
/// one source of those words, which the pushed phase ([`words`]), the Hosts row's request in flight
/// (`crate::hosts::offers::Lifecycle::pending_words`) and a session's pending control
/// (`crate::session_list::environment::Pending::label`) all show, so the row and the session never word it apart.
pub(crate) fn changing_words(direction: LifecycleDirection) -> &'static str {
    match direction {
        LifecycleDirection::Suspending => "Suspending…",
        LifecycleDirection::Resuming => "Resuming…",
    }
}

/// Only a request made by Farhelm has an elapsed time (R-6HA0W, R-8AHAF).
/// A provider observation tells us when the helm saw the change, not who
/// asked or how long it has been in progress. Clamp clock skew to zero.
pub(crate) fn asked_ago(host: &HostView, now: SystemTime) -> Option<String> {
    let HostStateView::EnvironmentChanging {
        requested_at: Some(requested_at),
        ..
    } = host.state
    else {
        return None;
    };
    let provider = HostKind::of(host).provider()?;
    let now = now.duration_since(UNIX_EPOCH).map_or(0, |since| {
        i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
    });
    let seconds = now.saturating_sub(requested_at).max(0) / 1_000;
    Some(format!(
        "asked {} {seconds}s ago",
        ProviderUi(provider).lifecycle_asked()
    ))
}

/// The color group a phase's dot and words take, by what someone watching the panel should do about it. Deliberately
/// coarser than the words: the color is a category signal and the exact phase is right beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    /// All is well (`--ok`).
    Connected,
    /// An older or newer build, a sign-in, or ordinary connection retries (`--warn`).
    Advisory,
    /// Nothing to do yet (the quiet ink): connecting, or waiting on the provider. The old app set these in italics; the
    /// GUI bundles no italic face, so the port draws them upright (the parity file records it).
    Pending,
    /// Nothing is wrong and nothing changes by itself (the quiet ink): a suspended sandbox.
    Quiet,
    /// Stays as it is until someone acts (`--danger-strong`): a skew, either identity state, a duplicate, a retired
    /// entry, a stopped environment, a Farhelm that needs starting, a failed delete.
    Attention,
}

/// The tone of a phase (the old `phase_class`). A skewed host stays [`Tone::Attention`] even when it is the newer side,
/// since it cannot be used until one side is updated.
pub(crate) fn tone(state: &HostStateView) -> Tone {
    match state {
        HostStateView::Unreachable { .. } if supervisor_stopped(state) => Tone::Attention,
        HostStateView::Connected {
            newer_version: true,
            ..
        }
        | HostStateView::Connected {
            old_version: true, ..
        }
        | HostStateView::Unreachable { .. }
        | HostStateView::SignInNeeded
        | HostStateView::Connecting {
            stage: ConnectionStage::WaitingForSignIn,
            ..
        } => Tone::Advisory,
        HostStateView::Connected { .. } => Tone::Connected,
        HostStateView::Connecting { .. }
        | HostStateView::EnvironmentChanging { .. }
        | HostStateView::Deleting { failure: None } => Tone::Pending,
        HostStateView::Suspended { .. } => Tone::Quiet,
        HostStateView::VersionSkew { .. }
        | HostStateView::IdentityMismatch { .. }
        | HostStateView::OwnedElsewhere { .. }
        | HostStateView::IdentityUnverified { .. }
        | HostStateView::Duplicate { .. }
        | HostStateView::Retired { .. }
        | HostStateView::Stopped { .. }
        | HostStateView::Deleting { failure: Some(_) } => Tone::Attention,
    }
}

/// The tone of `host`'s phase as its row and its rail avatar show it: [`tone`], except that a host whose credentials
/// were not delivered ([`HostView::credential_warning`]), or a connected host whose forwards failed
/// ([`tunnel_warning`]), reads [`Tone::Advisory`]. A phase that is already
/// [`Tone::Attention`] keeps it: the host stays unusable until someone acts, and an amber dot would understate that
/// (R-X5SGW, the dot keeps the phase's meaning). The words stay the phase's either way: delivery and forwarding are
/// independent of the supervisor's connection, and the details say what failed.
pub(crate) fn host_tone(host: &HostView) -> Tone {
    let phase = tone(&host.state);
    if phase != Tone::Attention
        && (host.credential_warning.is_some() || tunnel_warning(host).is_some())
    {
        return Tone::Advisory;
    }
    phase
}

/// The helm reports live mappings and health on the SSH host entry or the nested environment view.
/// A saved list can already have changed while the helm reconnects, so it can't tell us what's listening.
fn tunnels(host: &HostView) -> Option<&TunnelView> {
    host.tunnels
        .as_ref()
        .or_else(|| host.environment.as_ref()?.tunnels.as_ref())
}

/// A connected host's agents may work even while their inference endpoint is unreachable. Warn on all
/// three surfaces, but only promise a retry on the rail when the helm reports one. An unreadable saved
/// list, for instance, fails without a retry. The initial connection attempt has no failure yet.
pub(crate) fn tunnel_warning(host: &HostView) -> Option<&'static str> {
    if !matches!(host.state, HostStateView::Connected { .. }) {
        return None;
    }
    match &tunnels(host)?.state {
        TunnelState::Failed { .. } => Some("tunnels failed"),
        TunnelState::Retrying {
            reason: Some(_), ..
        } => Some("tunnels failed, retrying"),
        TunnelState::Up | TunnelState::Retrying { reason: None, .. } => None,
    }
}

/// `line` with the hover on a phase's words added: for a host running a newer Farhelm, both builds (and both protocols
/// for a skew) and the remedy, which is updating the helm; for any other host, the words themselves.
///
/// It extends the caller's sentence instead of returning text because the reported build is host text (R-N9C6S,
/// R-V21EK): flattened into a string it would lose its isolate, and a build with right-to-left letters would reorder the
/// words around it. The rail adds it after the host's name, and the Hosts row shows it alone.
///
/// The helm's own build for a connected host is this build's (`farhelm_proto::BUILD_VERSION`): the desktop app embeds
/// the helm it shows, so the two are one build, as the old page was served by its own helm. A skewed host's versions
/// come from the helm's refusal.
pub(crate) fn hover(line: HostSentence, state: &HostStateView) -> HostSentence {
    match state {
        HostStateView::Connected {
            newer_version: true,
            build_version,
            ..
        } => line
            .text("This host runs Farhelm ")
            .host(&pushed(build_version))
            .text(format!(
                ", which is newer than your helm ({}). Update Farhelm on this machine.",
                farhelm_proto::BUILD_VERSION,
            )),
        HostStateView::VersionSkew {
            peer_protocol,
            peer_build,
            our_protocol,
            our_build,
            ..
        } if peer_protocol > our_protocol => line
            .text("This host runs Farhelm ")
            .host(&pushed(peer_build))
            .text(format!(
                " (protocol {peer_protocol}), which is newer than your helm ("
            ))
            .host(&pushed(our_build))
            .text(format!(
                ", protocol {our_protocol}). Update Farhelm on this machine."
            )),
        _ => line.text(words(state)),
    }
}

// ---- Detail lines ----------------------------------------------------------------------------------------------------

/// A value the helm pushed for this host (an error, a build), taken as host text where the detail lines and the hover
/// read it.
fn pushed(value: &str) -> HostText {
    HostText::from_host(value)
}

/// Hosts and Copy get the full diagnostic, including the command that can name an aliased address.
pub(crate) fn failure_line(line: HostSentence, failure: &ConnectionFailure) -> HostSentence {
    line.host_lines(&pushed(&failure.detail))
}

/// An install id the helm pushed for this host, in the identity spelling ([`HostText::identity`]): every space and
/// other non-ASCII or look-alike character written out, so two ids the user compares (recorded against reported, this
/// entry's against its twin's) never look alike, as R-ZTSHZ asks of identities and the old app's `display_identity`
/// did.
fn install_id(value: &str) -> HostText {
    HostText::identity(value)
}

/// What a detail line is, which decides its ink: what the helm knows in the quiet ink, what to do in the ordinary one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Evidence,
    Remedy,
}

/// An environment's details open with its name, recipe, container host and size. On both environment
/// and ordinary SSH hosts, live tunnel health and one line per mapping precede any credential delivery
/// warning. Then come the destination behind an alias, the evidence for the phase and the remedy where
/// waiting will not help. Hosts draws the local reopen instruction separately, ahead of the last connection error
/// (R-PJQMQ). `twin` finds another host by id, since the duplicate lines name the entry that holds the
/// same machine and advise by its kind, or gives `None` when the registry does not list it. `zone` is the viewer's
/// time zone, for the times the evidence gives.
///
/// When `failure_shown`, Last connection error already covers the last failed attempt. Keep the current
/// attempt and the local supervisor's plain explanation. Neither is part of the duplicated diagnostic.
///
/// Each line is drawn under `host-detail-<host id>-<n>`, numbered from 0 in this order, which is how the panel's tests
/// and the agent bridge find a row's lines.
pub(crate) fn detail_lines<'a>(
    host: &HostView,
    twin: impl Fn(i64) -> Option<&'a HostView>,
    zone: Zone,
    failure_shown: bool,
) -> Vec<(Kind, HostSentence)> {
    let id = host.id;
    let numbered =
        |n: usize| HostSentence::new(SharedString::from(format!("host-detail-{id}-{n}")));
    let mut lines = Vec::new();
    lines.extend(machine_line(numbered(lines.len()), host).map(|line| (Kind::Evidence, line)));
    if let Some(view) = tunnels(host) {
        let first = lines.len();
        lines
            .extend(tunnel_lines(view, |n| numbered(first + n)).map(|line| (Kind::Evidence, line)));
    }
    // The helm's reason, which may quote the provider or the machine, so host text.
    if let Some(reason) = host.credential_warning.as_deref() {
        let line = numbered(lines.len())
            .text("Credentials not delivered: ")
            .host(&pushed(reason));
        lines.push((Kind::Evidence, line));
    }
    // Only behind an alias: an unaliased host's name already is its destination.
    if let (Some(_), Some(destination)) = (&host.alias, &host.destination) {
        lines.push((
            Kind::Evidence,
            numbered(lines.len())
                .text("Destination: ")
                .mono(&pushed(destination)),
        ));
    }
    // The short error and the copyable diagnostic can have different wording and line breaks.
    // Use the phase, not a comparison of their text, to tell which evidence it replaces.
    let line = numbered(lines.len());
    let phase = match &host.state {
        HostStateView::Unreachable { .. }
            if failure_shown && !local_supervisor_stopped(&host.state) =>
        {
            None
        }
        HostStateView::Connecting { attempt, stage, .. } if failure_shown => {
            Some(line.text(attempt_progress(*attempt, stage)))
        }
        _ => Some(host_evidence(line, host, &twin, zone)),
    };
    lines.extend(phase.map(|line| (Kind::Evidence, line)));
    let last = remedy(numbered(lines.len()), host, &twin);
    lines.extend(last.map(|line| (Kind::Remedy, line)));
    lines
}

/// The progress card's connection detail for `host`, drawn under `id`. Keep the error here even when Hosts
/// shows it separately. Return `None` while the host is connected, when the card has no
/// connection section (the old card's `host_state_detail`, shown only while `!is_connected`). The card follows the host
/// entry, not the run, so a host that reconnects mid-run loses the section at the next push. `twin` finds a duplicate's
/// other entry, as for the row, and `zone` is the viewer's, for the times the line gives. After the other
/// entry has gone, include the Retry instruction here too. The card has no separate remedy line.
pub(crate) fn connection_line<'a>(
    host: &HostView,
    id: impl Into<gpui::ElementId>,
    twin: impl Fn(i64) -> Option<&'a HostView>,
    zone: Zone,
) -> Option<HostSentence> {
    match host.state {
        HostStateView::Connected { .. } => None,
        HostStateView::Duplicate { twin: other, .. } if twin(other).is_none() => Some(
            host_evidence(HostSentence::new(id), host, &twin, zone)
                .text(" ")
                .text(DUPLICATE_RETRY),
        ),
        _ => Some(host_evidence(HostSentence::new(id), host, &twin, zone)),
    }
}

/// Keep the exact resource name in Details even if the row above shows
/// an alias or a recipe and suffix. The place and allocated size refer to
/// this machine, independent of subsequent recipe edits.
fn machine_line(line: HostSentence, host: &HostView) -> Option<HostSentence> {
    let provider = HostKind::of(host).provider()?;
    let environment = host.environment.as_ref()?;
    let mut line = line
        .text(format!("{}: ", ProviderUi(provider).locality_label()))
        .host(&pushed(&environment.name))
        .text(" · Recipe: ")
        .host(&pushed(environment.target.recipe()));
    if let Some(place) = environment.place_name.as_deref() {
        line = ProviderUi(provider).place_detail(line, &pushed(place));
    }
    if let Some(size) = environment.size {
        line = line.text(format!(
            " · {} · {} GB memory",
            cpu_count(size.cpus),
            size.memory_gb
        ));
    }
    Some(line)
}

/// Show live tunnel health and the reason for a failure, then one line per forward.
/// The retry delay is the length of the backoff. It can't tell us how much time remains.
fn tunnel_lines<'a>(
    view: &'a TunnelView,
    line: impl Fn(usize) -> HostSentence + 'a,
) -> impl Iterator<Item = HostSentence> + 'a {
    let health = match &view.state {
        TunnelState::Up => line(0).text("Tunnels up"),
        TunnelState::Failed { reason } => line(0).text("Tunnels failed: ").host(&pushed(reason)),
        TunnelState::Retrying {
            reason: Some(reason),
            ..
        } => line(0)
            .text("Tunnels failed (retrying): ")
            .host(&pushed(reason)),
        TunnelState::Retrying { reason: None, .. } => line(0).text("Tunnels connecting…"),
    };
    let forwards = view.tunnels.iter().enumerate().map(move |(n, tunnel)| {
        line(n + 1)
            .text(format!("127.0.0.1:{} → ", tunnel.sandbox_port))
            .host(&pushed(&tunnel.host))
            .text(format!(":{}", tunnel.port))
    });
    std::iter::once(health).chain(forwards)
}

/// The generic provider line describes the direction alone. The host-specific
/// line can also distinguish starting a stopped container from resuming it.
fn lifecycle_infinitive(direction: &LifecycleDirection, starting: bool) -> &'static str {
    match (direction, starting) {
        (LifecycleDirection::Suspending, _) => "suspend",
        (LifecycleDirection::Resuming, true) => "start",
        (LifecycleDirection::Resuming, false) => "resume",
    }
}

/// Hosts and the unavailable session card share the provider's wording for transitions, suspensions and deletions.
/// A stopped container's start has its own verb even though the lifecycle direction is Resuming.
/// A sign-in wait has a more specific explanation while the helm remembers the outcome.
pub(crate) fn host_evidence<'a>(
    line: HostSentence,
    host: &HostView,
    twin: &impl Fn(i64) -> Option<&'a HostView>,
    zone: Zone,
) -> HostSentence {
    if host.state == HostStateView::SignInNeeded
        && let Some(words) = crate::sign_in::outcome_words(host)
    {
        return line.text(words);
    }
    match (&host.state, HostKind::of(host).provider()) {
        (
            HostStateView::Suspended {
                observed_at,
                suspended_by_farhelm_at,
                suspend_cause,
                resume_failed,
            },
            Some(provider),
        ) => ProviderUi(provider).suspended_detail(
            line,
            *observed_at,
            suspended_by_farhelm_at.map(|at| (at, *suspend_cause)),
            host.is_session_owned,
            resume_failed.as_deref(),
            zone,
        ),
        // The old `lifecycle_request_detail`: whom Farhelm asked, in the provider's words.
        (
            HostStateView::EnvironmentChanging {
                starting,
                direction,
                requested_at: Some(requested_at),
                ..
            },
            Some(provider),
        ) => line.text(format!(
            "Asked {} to {} at {}. Waiting for confirmation.",
            ProviderUi(provider).lifecycle_asked(),
            lifecycle_infinitive(direction, *starting),
            local_time::stamp(requested_at / 1000, zone)
        )),
        (HostStateView::Stopped { start_failed }, Some(provider)) => stopped_line(
            line.text(ProviderUi(provider).stopped_evidence()),
            start_failed.as_deref(),
        ),
        (HostStateView::Deleting { failure }, Some(provider)) => {
            let line = line.text(ProviderUi(provider).deleting_detail(failure.is_some()));
            match failure {
                Some(reason) => line.text(": ").host_lines(&pushed(reason)),
                None => line,
            }
        }
        _ => evidence(line, &host.state, twin, zone),
    }
}

/// A failed start can include host output. Keep that evidence separate from the app's remedy.
fn stopped_line(line: HostSentence, start_failed: Option<&str>) -> HostSentence {
    match start_failed {
        Some(reason) => line.text(" Start failed: ").host_lines(&pushed(reason)),
        None => line,
    }
}

/// Keep the current attempt independent of the previous failure. Hosts can show them
/// separately while the progress and session cards need both in a single sentence.
fn attempt_progress(attempt: u32, stage: &ConnectionStage) -> String {
    let progress = match stage {
        ConnectionStage::WaitingToConnect => "waiting for the next connection attempt…",
        ConnectionStage::ConnectingToHost => "connecting to the host…",
        ConnectionStage::WaitingForSignIn => "waiting for sign-in…",
        ConnectionStage::ConnectingToSupervisor => "connecting to the local supervisor…",
        ConnectionStage::WaitingForHello => "waiting for the supervisor to answer…",
        ConnectionStage::SettingUp => "finishing connection setup…",
    };
    format!("Attempt {}: {progress}", attempt.max(1))
}

/// What the helm knows about the host's phase (the old `state_detail`), appended to `line`. For a connected host this
/// one line is its version, identity and session count. Visible to the crate for the session pane's unavailable card,
/// whose smaller diagnostics line is this one after the host's name, as the old card's was. The progress card reaches it
/// through [`connection_line`]. The times it gives (when a suspension was noticed, when a provider was asked) are the
/// viewer's local time in `zone`.
pub(crate) fn evidence<'a>(
    line: HostSentence,
    state: &HostStateView,
    twin: &impl Fn(i64) -> Option<&'a HostView>,
    zone: Zone,
) -> HostSentence {
    match state {
        HostStateView::Connecting {
            attempt,
            stage,
            last_error,
        } => {
            let lead = attempt_progress(*attempt, stage);
            match last_error {
                Some(error) => line
                    .text(format!("{lead} (last error: "))
                    .host_lines(&pushed(error))
                    .text(")"),
                None => line.text(lead),
            }
        }
        // Hosts keeps the socket error under Last connection error. The card needs only the cause (R-PJQMQ).
        HostStateView::Unreachable { .. } if local_supervisor_stopped(state) => {
            line.text("No supervisor is running on this machine.")
        }
        HostStateView::Unreachable { last_error, .. } => {
            if last_error.trim().is_empty() {
                line.text("The host did not answer")
            } else {
                line.host_lines(&pushed(last_error))
            }
        }
        HostStateView::Connected {
            identity,
            build_version,
            refresh,
            ..
        } => {
            let line = line.text("Farhelm ").mono(&pushed(build_version));
            let line = match identity {
                Some(identity) => line.text(" · ID ").mono(&install_id(identity)),
                None => line.text(" · no ID reported"),
            };
            let line = line.text(" · ");
            match refresh {
                RefreshView::Pending => line.text("loading sessions…"),
                RefreshView::Ok { sessions: 1 } => line.text("1 session"),
                RefreshView::Ok { sessions } => line.text(format!("{sessions} sessions")),
                RefreshView::Failed { error } => line
                    .text("couldn't refresh sessions (showing last known list): ")
                    .host(&pushed(error)),
            }
        }
        HostStateView::VersionSkew {
            peer_protocol,
            peer_build,
            our_protocol,
            our_build,
            ..
        } => line
            .text("Host runs Farhelm ")
            .mono(&pushed(peer_build))
            .text(format!(
                " (protocol {peer_protocol}), but this helm runs Farhelm "
            ))
            .mono(&pushed(our_build))
            .text(format!(" (protocol {our_protocol}).")),
        HostStateView::IdentityMismatch { recorded, reported } => line
            .text("Expected host ID ")
            .host(&install_id(recorded))
            .text(", but this address now reports ")
            .host(&install_id(reported))
            .text(". Farhelm won't connect until you choose what to do from this host's menu in Hosts."),
        HostStateView::OwnedElsewhere { owner, suspending_observed_at, .. } => {
            let line = line.text("Helm ").mono(&pushed(&owner.tag));
            let line = if owner.connected {
                line.text(", connected now")
            } else {
                line.text(format!(", last connected {}", local_time::stamp(owner.last_connected_at, zone)))
            };
            // The ownership refusal stops automatic checks. Give the user the
            // observation and the action that can refresh it (R-Y54PP).
            match suspending_observed_at {
                Some(at) => line.text(format!(
                    ". {} (noticed at {}). Choose Retry in Hosts to check again.",
                    changing_words(LifecycleDirection::Suspending),
                    local_time::stamp(at / 1000, zone),
                )),
                None => line,
            }
        }
        HostStateView::IdentityUnverified { recorded } => line
            .text(
                "This host didn't report a host ID, so Farhelm can't verify it matches the expected host (",
            )
            .host(&install_id(recorded))
            .text(")."),
        HostStateView::Duplicate { twin: id, identity } => match twin(*id) {
            Some(other) => line
                .text("This address points to the same machine as ")
                .host(&display_name(other))
                .text(" (host ID ")
                .host(&install_id(identity))
                .text("), so Farhelm didn't connect it again."),
            None => line
                .text("Another host had this host ID (")
                .host(&install_id(identity))
                .text("), but it has since been removed."),
        },
        HostStateView::Retired { reason } => {
            if reason.trim().is_empty() {
                line.text("Farhelm stopped trying to connect to this host.")
            } else {
                line.host(&pushed(reason))
            }
        }
        // Only the running helm knows how the last sign-in ended. Callers with
        // that evidence use host_evidence. A restored wait has just the phase.
        HostStateView::SignInNeeded => line.text("SSH sign-in did not finish."),
        // A host with a provider gets its provider's words ([`host_evidence`]); these are the old app's words without
        // one, for the unavailable session card, which words its host's phase from the state alone.
        HostStateView::Deleting { failure: None } => line.text("Deleting this host…"),
        HostStateView::Deleting {
            failure: Some(reason),
        } => line
            .text("Failed to delete this host: ")
            .host_lines(&pushed(reason)),
        HostStateView::Suspended {
            observed_at,
            suspended_by_farhelm_at,
            resume_failed,
            ..
        } => {
            let line = line.text(format!(
                "{} at {}",
                if suspended_by_farhelm_at.is_some() {
                    "Suspended by Farhelm"
                } else {
                    "Found suspended"
                },
                local_time::stamp(suspended_by_farhelm_at.unwrap_or(*observed_at) / 1000, zone)
            ));
            match resume_failed {
                Some(reason) => line.text(". Resume failed: ").host(&pushed(reason)),
                None => line,
            }
        }
        HostStateView::EnvironmentChanging {
            direction,
            requested_at: Some(requested_at),
            ..
        } => line.text(format!(
            "Requested {} at {}. Waiting for confirmation.",
            lifecycle_infinitive(direction, false),
            local_time::stamp(requested_at / 1000, zone)
        )),
        // A change first seen at the provider has no request to attribute to Farhelm.
        HostStateView::EnvironmentChanging {
            direction: LifecycleDirection::Suspending,
            observed_at: Some(observed_at),
            ..
        } => line.text(format!(
            "Found suspending at {}. Waiting for confirmation.",
            local_time::stamp(observed_at / 1000, zone)
        )),
        HostStateView::EnvironmentChanging { .. } => line.text("Waiting for confirmation."),
        HostStateView::Stopped { start_failed } => stopped_line(
            line.text("Environment is stopped. Resume to start it again."),
            start_failed.as_deref(),
        ),
    }
}

/// Whether what [`remedy`] says to do about `host` is done in Host settings, at its SSH destination, so the remedy gets
/// a button that opens it there (R-9BKQW). Only a changed identity on an ordinary SSH host: every other kind's advice for
/// it names no destination, since its address is Farhelm's to manage, and a button would lead to a dialog with nothing
/// to fix it with. On an SSH host, a duplicate's and an unverified identity's remedies mention the SSH destination too,
/// but R-9BKQW does not list them, so they get no **Open Host settings** button. [`fixed_in_hosts`] decides **Open Hosts**.
pub(crate) fn fixed_in_settings(host: &HostView) -> bool {
    matches!(host.state, HostStateView::IdentityMismatch { .. })
        && HostKind::of(host).edits_destination()
}

/// Does [`remedy`] point to a host menu action the session card doesn't offer (R-08DR0)?
/// Pass the actual advice before substituting fallback text. In particular, [`duplicate_remedy`]
/// can find no safe action for either entry. A live SSH question and confirmed absence
/// can replace this advice on the card and decide the button there.
pub(crate) fn fixed_in_hosts(host: &HostView, advice: Option<&HostSentence>) -> bool {
    let kind = HostKind::of(host);
    match &host.state {
        HostStateView::IdentityMismatch { .. }
        | HostStateView::OwnedElsewhere { .. }
        | HostStateView::Retired { .. }
        | HostStateView::Deleting { failure: Some(_) } => true,
        HostStateView::IdentityUnverified { .. } => {
            kind.edits_destination() || kind.provider().is_some()
        }
        HostStateView::Duplicate { .. } => advice.is_some(),
        // Match the helm's skew_remediation and panel_can_update (R-NH767). A relative
        // program path requires a manual update. The remedy itself can contain arbitrary
        // host names, so looking for the word "Hosts" in it would be wrong.
        HostStateView::VersionSkew { .. } => {
            advice.is_some()
                && !runs_newer_version(&host.state)
                && kind.updates_from_panel()
                && host
                    .remote_farhelm
                    .as_deref()
                    .is_none_or(|path| std::path::Path::new(path).is_absolute())
        }
        HostStateView::Unreachable { .. } => remote_supervisor_stopped(&host.state),
        HostStateView::SignInNeeded
        | HostStateView::Connecting { .. }
        | HostStateView::Connected { .. }
        | HostStateView::Suspended { .. }
        | HostStateView::Stopped { .. }
        | HostStateView::EnvironmentChanging { .. }
        | HostStateView::Deleting { failure: None } => false,
    }
}

/// Hosts shows this before the dial failure. The session card and row hover give the same advice.
pub(crate) const LOCAL_REMEDY: &str = "Quit and reopen Farhelm to start the local supervisor.";

/// Only remedies following the evidence belong here. The local reopen instruction comes first (R-PJQMQ).
/// A connected host can still be too new. Include the hover's comparison for keyboard users.
///
/// A changed, missing or duplicate identity is worded by the kind of host (R-NEN0F, R-JWFRY, R-DRFP1): only an ordinary
/// SSH host has a destination to change, a sandbox or container has its own Delete command instead of Remove, and the
/// computer Farhelm runs on has neither. Advice that named something the host lacks sent the user looking for a setting
/// that is not there.
///
/// The remedy is appended to `line`. The unavailable session card reuses it where the same words
/// work outside Hosts. For example, the card has to tell the user where to find the host's menu.
pub(crate) fn remedy<'a>(
    line: HostSentence,
    host: &HostView,
    twin: &impl Fn(i64) -> Option<&'a HostView>,
) -> Option<HostSentence> {
    let kind = HostKind::of(host);
    let delete = kind
        .provider()
        .map(|provider| ProviderUi(provider).host_delete_label());
    match &host.state {
        HostStateView::Connecting {
            stage: ConnectionStage::WaitingForSignIn,
            ..
        } => Some(line.text("Answer the SSH sign-in prompt to continue.")),
        HostStateView::Connected {
            newer_version: true,
            ..
        } => Some(hover(line, &host.state)),
        HostStateView::Unreachable { .. }
            if remote_supervisor_stopped(&host.state) && missing_environment(host).is_none() =>
        {
            Some(line.text("Choose Update from this host's menu in Hosts to start it."))
        }
        HostStateView::Unreachable { .. }
        | HostStateView::Connecting { .. }
        | HostStateView::Connected { .. }
        | HostStateView::Suspended { .. }
        | HostStateView::Stopped { .. }
        | HostStateView::EnvironmentChanging { .. }
        | HostStateView::Deleting { failure: None } => None,
        // The helm's own sentence, verbatim: it knows which side is behind.
        HostStateView::VersionSkew { remediation, .. } => {
            (!remediation.trim().is_empty()).then(|| line.host(&pushed(remediation)))
        }
        HostStateView::IdentityMismatch { .. } => {
            let choice = match delete {
                _ if kind.edits_destination() => {
                    ", or fix its SSH destination in Host settings".to_owned()
                }
                Some(delete) => {
                    format!(" if you expected this change, or choose {delete}")
                }
                None => " if you expected this change".to_owned(),
            };
            Some(line.text(format!(
                "Choose Adopt from this host's menu in Hosts{choice}. {ADOPT_SESSIONS} {}",
                adopting_resets(kind)
            )))
        }
        HostStateView::OwnedElsewhere { .. } => Some(line.text(
            "Use Take over in Hosts to manage this host and its sessions from this Farhelm.",
        )),
        HostStateView::IdentityUnverified { .. } => {
            let choice = match delete {
                _ if kind.edits_destination() => {
                    ", or use its menu in Hosts to change its SSH destination or remove it"
                        .to_owned()
                }
                Some(delete) => format!(", or choose {delete} from its menu in Hosts"),
                None => String::new(),
            };
            Some(line.text(format!(
                "Fix or update Farhelm on this host{choice}. Farhelm keeps retrying and will reconnect \
                 automatically once it reports its ID again."
            )))
        }
        HostStateView::Duplicate { twin: id, .. } => {
            duplicate_remedy(line, kind, delete, twin(*id))
        }
        HostStateView::Retired { .. } => {
            Some(line.text("Choose Retry from this host's menu in Hosts to reconnect."))
        }
        HostStateView::SignInNeeded => Some(line.text("Choose Sign in to try again.")),
        HostStateView::Deleting { failure: Some(_) } => {
            Some(line.text("Choose Retry from this host's menu in Hosts to try deleting it again."))
        }
    }
}

/// A different ID can mean the address now reaches another machine. Losing the listing here
/// says nothing about whether work on the old machine stopped (R-VDHBP).
pub(crate) const ADOPT_SESSIONS: &str = "If you adopt, the old sessions disappear from your session list. They may still be running on the old host.";

/// The mismatch remedy, menu help and question describe the same losses (R-NQMYN).
/// Only the host's choices go. The credentials themselves stay in the catalog.
/// Warn about disabled container templates (R-43XN2) and cleared recent setups (R-9E7MH)
/// wherever the host can hold containers, regardless of what the app currently lists.
pub(crate) fn adopting_resets(kind: HostKind) -> String {
    let mut warning = String::from("Adopting resets all five permissions to ask.");
    if kind.offers_credentials() {
        warning.push_str(" Farhelm clears this host's credential choices and outbound tunnels.");
    }
    if kind.holds_containers() {
        warning.push_str(" It clears recent container setups and disables container templates that use this host.");
    }
    warning
}

/// Removing the other entry leaves this one waiting for an explicit Retry (R-Y54PP).
const DUPLICATE_RETRY: &str = "Choose Retry from this host's menu in Hosts to connect it.";

/// [`remedy`] for an entry of `kind` whose machine another entry, `other`, already holds: which of the two to give up.
/// `other` is `None` once that entry is no longer listed, and `delete` is the entry's own Delete command, if it has one.
///
/// The advice is to remove the other entry only where that merely forgets it ([`HostKind::removal_only_forgets`]). The
/// computer Farhelm runs on has no Remove at all, and removing a sandbox or a container deletes its machine, so beside
/// one of those the entry to give up is this one (R-JWFRY). Where this entry cannot be given up either (this computer
/// beside a sandbox), there is nothing safe to advise, and the answer is `None`: the evidence line alone says which
/// entry holds the machine.
fn duplicate_remedy(
    line: HostSentence,
    kind: HostKind,
    delete: Option<&'static str>,
    other: Option<&HostView>,
) -> Option<HostSentence> {
    let Some(other) = other else {
        return Some(line.text(DUPLICATE_RETRY));
    };
    if kind.edits_destination() {
        return Some(if HostKind::of(other).removal_only_forgets() {
            line.text("In Hosts, remove ")
                .host(&display_name(other))
                .text(" or change this host's SSH destination, then choose Retry.")
        } else {
            line.text("In Hosts, remove this host or change its SSH destination and choose Retry.")
        });
    }
    if HostKind::of(other).removal_only_forgets() {
        let line = line.text("In Hosts, remove ").host(&display_name(other));
        return Some(match delete {
            Some(delete) => line.text(format!(
                " and choose Retry, or choose {delete} from this host's menu."
            )),
            None => line.text(", then choose Retry."),
        });
    }
    delete.map(|delete| line.text(format!("Choose {delete} from this host's menu in Hosts.")))
}
