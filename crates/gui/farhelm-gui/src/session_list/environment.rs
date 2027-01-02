//! Environment sessions: a session whose host is a disposable environment Farhelm made for it (a Tensorlake sandbox or a
//! Podman container), and the Suspend, Resume and Stop and suspend its row menu and header offer.
//!
//! CONTRACT/environments-sandbox-sessions.md and CONTRACT/environments-containers.md: such a session's host label is
//! "<recipe> sandbox" or "<recipe> container on <host>", with the provider's mark in the session's metadata; suspended
//! rows have a pause-marked **Suspended** badge; the row menu offers Suspend or Resume and Stop and suspend, and the
//! header offers Suspend immediately left of the provider's Stop control, Resume as the filled primary control while
//! suspended. Ported from the old app's `sandbox_sessions.rs` (`owned_host`, `frozen`, `suspend_asks`, `Operation`
//! and `Controls`) and the environment parts of `list/row.rs` and `session_view.rs` at the reference commit. Provider
//! wording belongs in [`crate::environment_ui`] (AGENTS.md, "Code rules"). Here's the TLDR of the rules:
//!
//! - **What makes a session an environment session** is its host alone ([`Environment::of`]): a session-owned host the
//!   helm describes an environment for, never its kind string, the session's title or a provider's binding. A retired
//!   containerized session is never one (`super::retired`): it supports Delete only.
//! - **The Stop control** comes from the provider's session-owned Stop policy ([`stop_disposition`]). Only a
//!   resolved host can authorize plain Stop. A billed session's combined control stays visible while suspended.
//! - **The host's pushed phase** supplies [`super::availability`] with the facts it needs. A frozen environment
//!   blocks plain Stop, Restart and Replace. Resume replaces Suspend while the environment is suspended or stopped
//!   ([`Environment::resumable`]). An edited launch can wake it in that phase.
//!   Only Suspended draws the badge. A stopped container is never labelled Suspended.
//! - **Being deleted refuses everything** ([`Environment::deleting`]). While the helm pushes the host as Deleting (its
//!   Farhelm sealed it and the helm is destroying it, or a whole-environment Delete runs), or as Delete failed until
//!   a Retry in Hosts, every command of each of its sessions is refused, Delete and Clone included: nothing can reach a
//!   sealed supervisor, and the destruction under way is the only way forward (R-4S0RT: "its
//!   sessions show as being deleted with their actions unavailable"). The refusal goes through [`held`], so the row
//!   menu, the header, the Delete shortcut and bulk admission all refuse through `super::menu::refused` as for any
//!   other hold. In place of the stale cause the row and the details bar show the host's phase words ("Deleting…" or
//!   "Delete failed", the Hosts panel's) with the provider's reason as their help, and the row menu's Clone and
//!   Delete and the header's Stop, Clone and Delete give that reason ([`Environment::deleting`]), as does the line a
//!   bulk action leaves on such a session, which it leaves out of its question and its batch ([`deleting_reason`]):
//!   the old `being_deleted` and `deleting_reason`.
//! - **The verb is frozen at the click** ([`Asked`]): Suspend, Resume or Stop and suspend, and Stop's preconditions
//!   as the clicked row showed them. The activity read and the question can outlast the click, and an answer given
//!   after the phase changed (another viewer resumed it, say) still sends the captured verb, never a toggle of the new
//!   phase. A transition still in progress vetoes even the captured verb.
//! - **Resume never asks. Suspend asks unless the activity is known** ([`HostActivity::asks`]), the ordinary host Suspend
//!   activity check (R-0QQ0X). Its contract, which a caller must not loosen: the listing is a fresh
//!   `GET /api/sessions?host=<id>`, never the pushed list, which the window's query filters and the listing cap cuts
//!   (a Suspend authorized from it could freeze an agent the list never showed); it counts only when read whole, its
//!   `truncated` flag clear; the host must read connected with a successful refresh after the read answers;
//!   every listed status must be conclusive. Only Stop and suspend discounts work it will stop first.
//!   A stale or unknown status still asks ([`needs_confirmation`]), and a
//!   read that fails asks too. Stop and suspend also asks when an ordinary Stop of the row would
//!   ([`super::stop::asks`]), so with confirmations skipped it still asks when the activity says so: R-HXPNJ keeps the
//!   host-wide activity confirmation for it.
//! - **One request, on the session's key**, as the old per-session claim held it: [`Work::Suspend`], [`Work::Resume`]
//!   or [`Work::StopAndSuspend`]. While it is in flight the clicked session's other lifecycle commands are refused (a
//!   pending Resume refuses Delete), as `super::menu::refused` refuses on any request of the session; other sessions on
//!   the same host are not held until the provider's change is pushed (next rule), as the old claim held only its own
//!   session. The activity read holds the clicked session too ([`reading`]), as the old claim was held through it.
//!   The Hosts panel's Suspend and Resume (`crate::hosts::lifecycle`) run on the host's key instead, as the old panel's
//!   own per-host hold did, and share only the activity read ([`read_activity`]) and the commands
//!   ([`suspend_command`], [`resume_command`]) with these: neither surface waits for the other's request, which the
//!   pushed phase and the helm's lifecycle lock coordinate, as they did in the old app.
//! - **The 20-second bound and the pushed phase.** A Suspend or Resume 504 leaves the pushed phase to show how the
//!   change goes. For Stop and suspend, only a 504 with the helm's reply-bound marker means the outcome is unknown.
//!   The notice can appear during Stop, before the host phase moves. A supervisor timeout remains a Stop failure
//!   ([`settle`]). Failed suspension and incomplete cleanup after Stop offer Suspend with another activity check.
//!   Both the notice and the recovery offer clear on Suspended, Deleting or another session action. Other refusals
//!   stay on the session's key, with the action name before the helm's words on the row and header (`super::outcome`).
//!   The row and header show **Suspending…** or **Resuming…** from the pushed phase until it settles ([`pending`]).
//!   While the change runs, every session on the host refuses commands, Delete and Clone included ([`held`]). The
//!   changing phase (R-43KJ4) can arrive
//!   before the reply and hold other sessions even while the initiating session's request is still out.
//!
//! NOTE: A container host first checks its container over SSH, before the helm pushes the changing phase. When that
//! check alone outlasts the 20-second bound, the 504 arrives before any changing phase, and the session looks idle (its
//! commands no longer held) until the push; the old app waited on the request itself and had no such gap. The helm's
//! lifecycle lock still refuses a second Suspend or Resume meanwhile as busy.
//!
//! Suspend, Resume and Stop and suspend wait while this window's own launch targets the same host (R-ETMN8). The
//! launcher can claim the target while an activity read or question is open, so the request checks again when it sends.
//! The environment Delete is [`super::environment_delete`]'s, and its bulk form `super::bulk`'s.
//!
//! A failed deletion's reason ends "Open Hosts to retry deleting it.": the Hosts panel's menu offers that Retry
//! (`crate::hosts`'s remedies). Nothing here offers Retry, as the old row did not.

use std::collections::HashSet;
use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Collections, Method, PathError};
use farhelm_proto::ui_channel::{
    HelmMarker, HostStateView, HostView, RefreshView, SessionList, SessionRow,
};
use farhelm_proto::{EnvironmentHostView, SessionOwnedStop, SessionStopRequest};
use gpui::{AnyWindowHandle, App, BorrowAppContext as _, ElementId, Global, Window};
use serde_json::json;

use super::availability::SessionAction;
use super::bulk_environment::work;
use super::status::HostLookup;
use super::{bulk, menu, outcome};
use crate::components::{HoverHelp, Tier};
use crate::environment_ui::{ProviderUi, StopTarget, target_label, target_sentence};
use crate::host_text::{HostSentence, HostText};
use crate::hosts::identity::{full_name, phase, row_host_name};
use crate::hosts::offers::{HostKind, lifecycle_change, lifecycle_changing};
use crate::launcher::launch::host_lifecycle_refusal;
use crate::operations::{self, Command, NotStarted, OpKey, Outcome, Settled, Work};
use crate::prompt::{Answer, Attempt, Question};
use crate::session::{self, PerSession};

/// The badge's and the details bar's hover help for a suspended environment, the old `.status-badge`'s tooltip.
pub(super) const SUSPENDED_HELP: &str =
    "Suspended — processes are paused and will pick up where they left off when you resume";

/// The badge's word.
pub(super) const SUSPENDED: &str = "Suspended";

/// The HTTP gateway timeout status. Suspend, Resume and environment Delete treat a 504 as work that carries on past the
/// helm's host reply bound (`within_host_reply_bound_saying` in the helm's sessions module), here, in the environment
/// Delete (`super::environment_delete`), in the Hosts panel's Suspend and Resume (`crate::hosts::lifecycle`), and in its
/// Remove, Delete sandbox or container, and Retry on a failed deletion (`crate::hosts::remove`,
/// `crate::hosts::remedies`). Stop and suspend requires the helm's reply-bound marker as well, because a supervisor's
/// own Stop timeout also answers 504 and is a failure.
pub(crate) const CARRIES_ON: u16 = 504;

/// The Stop offered for a host, borrowing its environment at lookup and keeping only the shown facts in handlers.
/// A missing registry entry can't authorize plain Stop. Neither can an old entry retained after a failed refresh.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StopDisposition<T> {
    Plain,
    StopAndSuspend(T),
    Unresolved(&'static str),
}

/// Classify by registry id so even a queued bulk Stop can recheck after the row leaves the filtered listing.
pub(crate) fn stop_disposition(
    host: i64,
    collections: &Collections,
) -> StopDisposition<Environment<'_>> {
    let unresolved = StopDisposition::Unresolved(crate::environment_ui::STOP_UNRESOLVED);
    let HostLookup::Known(host) = HostLookup::of(collections, host) else {
        return unresolved;
    };
    if !host.is_session_owned {
        return StopDisposition::Plain;
    }
    let Some(env) = Environment::of_host(host) else {
        return unresolved;
    };
    match env.ui.0.session_owned_stop() {
        SessionOwnedStop::AllowPlainStop => StopDisposition::Plain,
        SessionOwnedStop::ReplaceWithStopAndSuspend => StopDisposition::StopAndSuspend(env),
    }
}

impl StopDisposition<Environment<'_>> {
    /// Bind the verb to the frame that named it. A later lookup can veto a click but can't change its meaning.
    pub(super) fn shown(self) -> StopDisposition<Shown> {
        match self {
            Self::Plain => StopDisposition::Plain,
            Self::Unresolved(reason) => StopDisposition::Unresolved(reason),
            Self::StopAndSuspend(env) => StopDisposition::StopAndSuspend(env.shown()),
        }
    }
}

// ---- What a session's environment is --------------------------------------------------------------------------------

/// A session's own environment: its host as the registry lists it, the environment the helm describes on it, and its
/// provider's words.
#[derive(Clone, Copy)]
pub(crate) struct Environment<'a> {
    pub(crate) host: &'a HostView,
    pub(super) described: &'a EnvironmentHostView,
    pub(crate) ui: ProviderUi,
}

impl<'a> Environment<'a> {
    /// `row`'s environment, or `None` for a session on an ordinary host, one the registry does not list, and a retired
    /// containerized session (the module docs' first rule).
    pub(crate) fn of(row: &SessionRow, collections: &'a Collections) -> Option<Environment<'a>> {
        if super::retired::is(row) {
            return None;
        }
        Environment::of_host(collections.get::<HostView>(&HostView::key(row.host))?)
    }

    /// `host`'s environment, when it is a session-owned host the helm describes one for.
    pub(crate) fn of_host(host: &'a HostView) -> Option<Environment<'a>> {
        let described = host
            .environment
            .as_ref()
            .filter(|_| host.is_session_owned)?;
        Some(Environment {
            host,
            described,
            ui: ProviderUi(described.target.provider()),
        })
    }

    /// The name the session's host goes by in its row's last line, its details bar and its menu's header: "<recipe>
    /// sandbox" or "<recipe> container on <place host>" ([`target_label`]). Raw host text, for the caller to escape.
    pub(crate) fn label(self) -> String {
        target_label(&self.described.target, self.described.place_name.as_deref())
    }

    /// The environment's own name, the sandbox's or the container's as its provider knows it: raw host text, empty when
    /// the helm has none. The Delete questions name the resource by it apart from the session's title
    /// (`super::environment_delete`).
    pub(crate) fn name(self) -> &'a str {
        &self.described.name
    }

    /// Suspension, a stopped container, a transition or deletion blocks plain Stop, Restart and Replace.
    /// An edited launch can sometimes wake the environment first ([`Self::permits_launch_preparation`]).
    pub(crate) fn frozen(self) -> bool {
        match self.host.state {
            HostStateView::Suspended { .. }
            | HostStateView::Stopped { .. }
            | HostStateView::Deleting { .. } => true,
            HostStateView::EnvironmentChanging { .. } | HostStateView::OwnedElsewhere { .. } => {
                lifecycle_changing(&self.host.state)
            }
            HostStateView::Connecting { .. }
            | HostStateView::Connected { .. }
            | HostStateView::Unreachable { .. }
            | HostStateView::SignInNeeded
            | HostStateView::VersionSkew { .. }
            | HostStateView::IdentityMismatch { .. }
            | HostStateView::IdentityUnverified { .. }
            | HostStateView::Duplicate { .. }
            | HostStateView::Retired { .. } => false,
        }
    }

    /// Whether the environment is stopped (a container found stopped), so its Resume starts it again rather than
    /// continuing its processes ([`ProviderUi::resume_help`]).
    pub(crate) fn stopped(self) -> bool {
        matches!(self.host.state, HostStateView::Stopped { .. })
    }

    /// Whether the row draws the Suspended badge: suspended alone, never stopped (R-0H0EZ: "Stopped is a container
    /// state of its own and is never labelled Suspended").
    pub(crate) fn suspended(self) -> bool {
        matches!(self.host.state, HostStateView::Suspended { .. })
    }

    /// When the control reads Resume, the same row cannot start Stop and suspend.
    pub(crate) fn resumable(self) -> bool {
        crate::hosts::offers::resumable(&self.host.state)
    }

    /// An edited restart or replacement can wake a resumable host before it talks to the supervisor. An environment
    /// changing state or being deleted cannot prepare a new launch.
    pub(crate) fn permits_launch_preparation(self) -> bool {
        !self.frozen() || self.resumable()
    }

    /// Whether the environment is between states, so neither Suspend nor Resume is offered: the provider is changing it
    /// (R-Y79SG: mid-transition there is "no competing lifecycle action"), or it is being deleted.
    pub(super) fn changing(self) -> bool {
        lifecycle_changing(&self.host.state)
            || matches!(self.host.state, HostStateView::Deleting { .. })
    }

    /// What its sessions show while the environment is being deleted (the module docs' "Being deleted" rule), `None`
    /// in every other phase: the old `being_deleted`, which a failed deletion keeps until a Retry succeeds.
    pub(crate) fn deleting(self) -> Option<Deleting> {
        let HostStateView::Deleting { failure } = &self.host.state else {
            return None;
        };
        Some(Deleting {
            ui: self.ui,
            failed: failure.is_some(),
            label: phase::words(&self.host.state),
            help: self.ui.session_deleting_help(failure.is_some()),
        })
    }
}

/// What a session shows in place of its stale cause while its environment is being deleted ([`Environment::deleting`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Deleting {
    /// Bulk controls need the facts behind the row's help to describe several hosts together.
    pub(crate) ui: ProviderUi,
    /// A failure holds the same controls as an ongoing deletion until the user retries in Hosts.
    pub(crate) failed: bool,
    /// The host's phase words, "Deleting…" or "Delete failed": the Hosts panel's (`hosts::identity::phase::words`),
    /// so the row and the panel never name the phase differently, as the old badge took the panel's label.
    pub(crate) label: &'static str,
    /// Why every action of the session is unavailable, in the provider's words
    /// ([`ProviderUi::session_deleting_help`]): the badge's help, and the reason the refused controls give.
    pub(crate) help: &'static str,
}

/// Whether the machine `row` runs on is being deleted, or a failed deletion of it waits for Retry: a sandbox or
/// container made for the session, or a sandbox that stands on its own in Hosts. [`Environment::deleting`] knows only
/// the first kind. Automatic selection skips both (R-6B2BH), since the session goes with the machine either way.
pub(super) fn machine_deleting(row: &SessionRow, collections: &Collections) -> bool {
    collections
        .get::<HostView>(&HostView::key(row.host))
        .is_some_and(|host| matches!(host.state, HostStateView::Deleting { .. }))
}

/// A Stop question or queued bulk Stop can outlive the session's row under a filter.
/// Look up deletion by the captured host so both still see a failure awaiting Retry.
pub(super) fn deleting_on_host(host: i64, collections: &Collections) -> Option<Deleting> {
    collections
        .get::<HostView>(&HostView::key(host))
        .and_then(Environment::of_host)
        .and_then(Environment::deleting)
}

/// Why `key`'s commands are refused because its environment is being deleted ([`Deleting::help`]), or `None` for a
/// session whose environment is not, or that is no environment session: [`Environment::deleting`] for a caller that
/// has only the key (bulk's skipped-row line). Read from the current UI session's
/// store now, as [`held`] reads it.
pub(crate) fn deleting_reason(key: &str, cx: &App) -> Option<&'static str> {
    of_key(key, cx)?.deleting().map(|deleting| deleting.help)
}

/// The environment of the session the current UI session's store holds under `key`, or `None` for a key with no row
/// and a session that is not an environment session ([`Environment::of`]).
pub(crate) fn of_key<'a>(key: &str, cx: &'a App) -> Option<Environment<'a>> {
    let collections = session::current_store(cx)?.read(cx).collections();
    Environment::of(collections.get::<SessionRow>(key)?, collections)
}

/// Only Stop and suspend can exempt known work. A stale reading or an incomplete
/// child roster still asks, even when the user has agreed to stop the parent.
/// Use the raw supervisor reading even if a blocked mark makes the row show Waiting.
pub(super) fn needs_confirmation(row: &SessionRow, exempt: bool) -> bool {
    row.stale || row.info.activity_uncertain() || (!exempt && row.info.reports_work())
}

/// What the quick switcher, a waiting line and Rename call the host of `row`: the label of the session's own
/// environment ([`Environment::label`]), so they name it as its sidebar row does (R-9V9W1, R-G5AX6), otherwise the
/// host's display name ([`row_host_name`]). For an environment that name would be the user's alias for it, or without
/// one the resource name Farhelm generated, which the user has no reason to know.
///
/// `None` when the helm sent no name. `collections` is where the environment is looked up, so without the host registry
/// every row has the helm's name.
pub(super) fn host_name(row: &SessionRow, collections: Option<&Collections>) -> Option<HostText> {
    match collections.and_then(|collections| Environment::of(row, collections)) {
        Some(environment) => Some(HostText::from_host(environment.label())),
        None => row_host_name(row, collections),
    }
}

/// Session metadata uses the sidebar label. Keep the recipe and place
/// separate so each gets its own direction isolate inside a longer sentence.
/// Until the registry arrives, the row's own name is all we have.
pub(crate) fn host_sentence(
    id: impl Into<ElementId>,
    row: &SessionRow,
    collections: Option<&Collections>,
) -> Option<HostSentence> {
    let line = HostSentence::new(id);
    if let Some(env) = collections.and_then(|c| Environment::of(row, c)) {
        return Some(target_sentence(
            line,
            &env.described.target,
            env.described.place_name.as_deref(),
        ));
    }
    row_host_name(row, collections).map(|name| line.host(&name))
}

/// A confirmation needs the environment's current alias or resource name too.
/// Use a stable per-row id when comparing successive versions of the question.
/// Check membership through [`Environment::of`] so retired containers keep
/// the row's host name even if the registry describes an environment.
pub(crate) fn host_sentence_with_exact(
    id: impl Into<ElementId>,
    row: &SessionRow,
    collections: &Collections,
    fallback: &'static str,
) -> HostSentence {
    if let Some(env) = Environment::of(row, collections) {
        return full_name(id, env.host);
    }
    let line = HostSentence::new(id);
    match row_host_name(row, Some(collections)) {
        Some(name) => line.host(&name),
        None => line.text(fallback),
    }
}

// ---- What the controls show ------------------------------------------------------------------------------------------

/// What an environment's control says while its request or the change it asked for is under way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pending {
    Suspending,
    Resuming,
    /// A Stop and suspend before its reply: the Stop half runs first, so it reads as a Stop.
    Stopping,
}

impl Pending {
    /// The words beside the spinner.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Pending::Suspending => {
                phase::changing_words(farhelm_proto::LifecycleDirection::Suspending)
            }
            Pending::Resuming => phase::changing_words(farhelm_proto::LifecycleDirection::Resuming),
            Pending::Stopping => super::stop::PROGRESS_LABEL,
        }
    }
}

/// What `key`'s row and header show as pending for its environment `environment`: this window's request while it is in
/// flight on the session's key, then the pushed phase while the provider changes the environment, which is what a 504
/// at the bound leaves to show (the module docs). For a suspension behind an ownership refusal (R-Y54PP),
/// hold commands but leave the ownership problem visible without a spinner.
pub(crate) fn pending(key: &str, environment: Environment, cx: &App) -> Option<Pending> {
    match outcome::in_flight(key, cx) {
        Some(Work::Suspend) => return Some(Pending::Suspending),
        Some(Work::Resume) => return Some(Pending::Resuming),
        Some(Work::StopAndSuspend) => return Some(Pending::Stopping),
        _ => {}
    }
    match &environment.host.state {
        HostStateView::EnvironmentChanging { direction, .. } => Some(match direction {
            farhelm_proto::LifecycleDirection::Suspending => Pending::Suspending,
            farhelm_proto::LifecycleDirection::Resuming => Pending::Resuming,
        }),
        _ => None,
    }
}

/// Whether this window has a Suspend in flight for the host that session `key` runs on: a Suspend or Stop and suspend
/// on the session's key, or the Hosts panel's Suspend on the host's key. The session pane holds back the reconnect card
/// meanwhile. No provider is compared: every provider's Suspend ends the terminal's stream.
pub(crate) fn suspend_in_flight(key: &str, cx: &App) -> bool {
    if matches!(
        outcome::in_flight(key, cx),
        Some(Work::Suspend | Work::StopAndSuspend)
    ) {
        return true;
    }
    let Some(operations) = session::current_operations(cx) else {
        return false;
    };
    let operations = operations.read(cx);
    let host = session::current_store(cx).and_then(|store| {
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(key)
            .map(|row| row.host)
    });
    host.is_some_and(|host| {
        operations.in_flight(&OpKey::host(&HostView::key(host))) == Some(Work::Suspend)
    })
}

/// [`pending`] for the row the current UI session's store holds under `key`, with its environment looked up; `None`
/// for a session that is not an environment session. What the list's and the header's spinners ask.
pub(crate) fn pending_of(key: &str, cx: &App) -> Option<Pending> {
    pending(key, of_key(key, cx)?, cx)
}

/// Whether `key`'s lifecycle commands are held by its environment beyond its own request in flight (the module docs'
/// "Being deleted" rule and its rules on the request and the bound): its activity read is out, or its environment's
/// pushed phase shows the provider's change still running or the environment being deleted, either of which holds
/// every session on that host whichever session asked. `super::menu::refused` reads it beside the session's own
/// request, so every surface that refuses on a pending request refuses on this too.
pub(super) fn held(key: &str, cx: &App) -> bool {
    if reading(key, cx) {
        return true;
    }
    of_key(key, cx).is_some_and(|environment| {
        lifecycle_changing(&environment.host.state)
            || matches!(environment.host.state, HostStateView::Deleting { .. })
    })
}

// ---- Asking and sending ---------------------------------------------------------------------------------------------

/// What the user asked for, frozen at the click (the module docs' third rule).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verb {
    Suspend,
    Resume,
    StopAndSuspend,
}

impl Verb {
    /// The action by the name of its button, for a line or a notice about it.
    pub(super) fn name(self) -> &'static str {
        match self {
            Verb::Suspend => "Suspend",
            Verb::Resume => "Resume",
            Verb::StopAndSuspend => "Stop and suspend",
        }
    }
}

/// One environment request as the click froze it: the session it was asked from, its host, the verb, and Stop's
/// preconditions from the clicked row (used by Stop and suspend alone).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Asked {
    pub(crate) key: String,
    pub(crate) host: i64,
    pub(crate) verb: Verb,
    pub(crate) guard: SessionStopRequest,
    /// The Stop and suspend confirmation and its guards use the same clicked row.
    stops: Option<StopTarget>,
    /// A later host activity check decides whether suspension needs a warning of its own.
    /// It can't change what work the clicked Stop showed or authorized.
    work_warning: Option<&'static str>,
}

/// Keep row-menu and confirmation wording aligned with the row state that supplies Stop's guards: the same tab list
/// that sets `refuse_if_tabs_open` decides whether the wording mentions tabs at all.
pub(crate) fn stop_target(row: &SessionRow) -> StopTarget {
    match (super::stop::shows_agent_ended(row), row.info.tabs.len()) {
        (false, 0) => StopTarget::ProgramWithoutTabs(super::stop::program_word(row)),
        (false, tabs) => StopTarget::ProgramWithTabs(super::stop::program_word(row), tabs),
        (true, 0) => StopTarget::EndedWithoutTabs,
        (true, tabs) => StopTarget::Tabs(tabs),
    }
}

/// Only discount known work from the suspension warning when Stop has consent to end it.
/// The activity read can find a busy agent where the user saw an idle or ended one.
pub(super) fn can_stop_work(guard: &SessionStopRequest) -> bool {
    !guard.refuse_if_agent_running && !guard.refuse_if_working
}

/// The part of an environment's state that decides which command its controls offer. Keep the provider and phase
/// with the session's action data so a late press cannot reverse the toggle or act on another environment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    pub(crate) host: i64,
    pub(crate) ui: ProviderUi,
    resumable: bool,
    stopped: bool,
}

impl Environment<'_> {
    /// The command offered by the environment's phase, independent of whether a pending operation holds the control.
    pub(super) fn shown(self) -> Shown {
        Shown {
            host: self.host.id,
            ui: self.ui,
            resumable: self.resumable(),
            stopped: self.stopped(),
        }
    }
}

/// What a Suspend's row or host says when its activity check answered after the user moved on, so no question opened
/// over what they turned to (R-V4P1S). Nothing was sent, so it asks for `action`, the button's name, again.
pub(crate) fn moved_on(action: &str) -> String {
    format!("Session check finished in the background. Choose {action} again to confirm.")
}

/// Use the verb the control showed. `stop` selects Stop and suspend. Otherwise the shown phase decides
/// between Suspend and Resume. [`menu::Actionable::allows_action`] refuses a changed phase before any read.
/// Resume goes at once. Suspend and Stop and suspend still read live host activity, which can require an additional
/// warning and leaves the original Stop guards intact.
///
/// `ask` opens the question where the control asks its questions and returns whether it opened. When it didn't, because
/// the user has moved on or turned to another session, the session's row says so ([`moved_on`]), as it says that a
/// launch or a host change started during the check: a press must not vanish (R-97RYH). A line left after a Stop keeps
/// its Suspend button, and the words go beside it ([`bulk::leave_line`]).
pub(crate) fn begin_shown(
    target: &menu::Actionable,
    stop: bool,
    window: AnyWindowHandle,
    cx: &mut App,
    ask: impl FnOnce(Asked, ProviderUi, &mut Window, &mut App) -> bool + 'static,
) {
    let Some(shown) = target.environment else {
        return;
    };
    let key = &target.key;
    let (verb, action) = if stop {
        (Verb::StopAndSuspend, SessionAction::StopAndSuspend)
    } else if shown.resumable {
        (Verb::Resume, SessionAction::Resume)
    } else {
        (Verb::Suspend, SessionAction::Suspend)
    };
    if !target.allows_action(action, cx) {
        return;
    }
    let (ui, host) = (shown.ui, shown.host);
    let asked = Asked {
        key: key.clone(),
        host,
        verb,
        guard: super::stop::guard(&target.row, target.skips_questions),
        stops: stop.then(|| stop_target(&target.row)),
        work_warning: if stop {
            super::stop::work_warning(&target.row)
        } else {
            None
        },
    };
    if verb == Verb::Resume {
        let _ = send(asked, cx);
        return;
    }
    // Stop and suspend also asks wherever an ordinary Stop of the clicked row would.
    let stop_asks = stop && super::stop::asks(&target.row, target.skips_questions);
    // The activity read may still ask about suspension. The user has already asked to stop the program.
    if stop && !stop_asks {
        crate::operations::starting_session_end(key, cx);
    }
    set_reading(key, true, cx);
    let reading = key.clone();
    let exclude = (stop && can_stop_work(&asked.guard)).then_some(key.as_str());
    let sent = read_activity(host, exclude, cx, move |activity_says_ask, cx| {
        // Cleared here, outside the window, so a window closed meanwhile cannot leave the session's commands
        // refused.
        set_reading(&reading, false, cx);
        let asks = stop_asks || activity_says_ask;
        let _ = window.update(cx, move |_, window, cx| {
            // Nothing else may redraw if the question does not open (the user moved on), and the control must not
            // stay drawn as reading.
            window.refresh();
            if let Some(refusal) = suspend_refusal(asked.host, cx) {
                explain(&asked, refusal, cx);
                return;
            }
            // The activity read can outlive the clicked agent. Do not open a
            // question bound to the new row with the old Stop wording.
            if stop
                && session::agent_changed(
                    &asked.key,
                    asked.guard.expected_agent_instance.as_deref(),
                    cx,
                )
            {
                explain(
                    &asked,
                    "The session's main program was replaced. Review the session and try again.",
                    cx,
                );
                return;
            }
            if !asks {
                let _ = send(asked, cx);
            } else if !ask(asked.clone(), ui, window, cx) {
                could_not_ask(&asked, cx);
            }
        });
    });
    if !sent {
        set_reading(key, false, cx);
    }
}

/// Read host `host`'s activity for a Suspend and tell `then` whether the Suspend asks first: the module docs' activity
/// rule, whose contract a caller must not loosen. The listing is a fresh `GET /api/sessions?host=<id>`, never the
/// pushed list. It counts only when read whole, with conclusive statuses and a host still connected with a successful
/// refresh when the read answers. Returns whether the read was sent. When it was not (no
/// UI session, an id that cannot be a query), `then` is never called, and the caller asks nothing. The Hosts panel
/// ([`crate::hosts::lifecycle`]) uses the same read and decision so both Suspends ask alike. It also needs the names.
/// Only Stop and suspend may supply `exclude_running_for`, the session whose program Stop ends before suspension.
/// Ordinary Suspend, including recovery after Stop, must check every session. This helm-local read can answer
/// while an ordered command waits on another host.
pub(crate) fn read_activity(
    host: i64,
    exclude_running_for: Option<&str>,
    cx: &mut App,
    then: impl FnOnce(bool, &mut App) + 'static,
) -> bool {
    let exclude = exclude_running_for.into_iter().map(str::to_owned).collect();
    read_host_activity(host, cx, move |activity, cx| {
        then(activity.asks(&exclude, cx), cx);
    })
}

/// A single host's answer, shared across revisions of a bulk question. Even idle sessions need
/// naming when another host triggers the question. Keep the Stop targets too. If one drops out of
/// an open question, the reworded question lists it among the sessions that freeze and its work
/// counts again. If one drops out before that, its host is left alone (R-KS7NC).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HostActivity {
    pub(crate) sessions: Rc<[SessionRow]>,
    /// A page can omit names even when every returned row is fresh.
    pub(crate) truncated: bool,
    /// Only a complete answer from a refreshed host can establish inactivity. A refresh
    /// after the answer can't retroactively vouch for the listing the helm sent earlier.
    verified_host: Option<i64>,
}

impl HostActivity {
    /// A read that failed or couldn't start requires consent even though there are no rows to show.
    pub(crate) fn unavailable() -> Self {
        Self {
            sessions: Rc::default(),
            truncated: false,
            verified_host: None,
        }
    }

    /// Distinguish inconclusive evidence from known work in the bulk warning.
    pub(super) fn uncertain(&self, cx: &App) -> bool {
        !self.verified_host.is_some_and(|host| refreshed(host, cx))
            || self
                .sessions
                .iter()
                .any(|row| row.stale || row.info.activity_uncertain())
    }

    /// Only Stop and suspend can exempt known work. In a group, pass just the
    /// remaining Stop targets whose guards permit stopping a running agent.
    pub(crate) fn asks(&self, exclude_running_for: &HashSet<String>, cx: &App) -> bool {
        !self.verified_host.is_some_and(|host| refreshed(host, cx))
            || self.sessions.iter().any(|row| {
                let exempt = Some(row.host) == self.verified_host
                    && exclude_running_for.contains(&row.info.id);
                needs_confirmation(row, exempt)
            })
    }
}

/// Fetch one unfiltered host listing independently of ordered commands. A false return
/// means the read never started and the caller won't get a callback. A UI reset drops
/// pending callbacks along with that UI session's [`Reading`] state.
pub(crate) fn read_host_activity(
    host: i64,
    cx: &mut App,
    then: impl FnOnce(HostActivity, &mut App) + 'static,
) -> bool {
    let Ok(path) = ApiPath::api(&["sessions"])
        .and_then(|path| path.with_query(&[("host", host.to_string().as_str())]))
    else {
        return false;
    };
    operations::read_unordered::<SessionList>(path, "GET /api/sessions", cx, move |listing, cx| {
        let activity = match listing {
            Ok(listing) => HostActivity {
                sessions: listing.sessions.into(),
                truncated: listing.truncated,
                verified_host: (!listing.truncated && refreshed(host, cx)).then_some(host),
            },
            Err(_) => HostActivity::unavailable(),
        };
        then(activity, cx);
    })
}

/// A failed registry or session refresh can leave a complete but old listing. Check again
/// at decision time since a host can disconnect while other activity reads are pending.
fn refreshed(host: i64, cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        matches!(
            HostLookup::of(store.read(cx).collections(), host),
            HostLookup::Known(host) if matches!(
                host.state,
                HostStateView::Connected { refresh: RefreshView::Ok { .. }, .. }
            )
        )
    })
}

/// A transition can start during the activity read or while the question is open.
/// Check the captured host directly, even if its session has left the listing.
pub(crate) fn lifecycle_refusal(host: i64, cx: &App) -> Option<&'static str> {
    host_lifecycle_refusal(host, cx).or_else(|| {
        let collections = session::current_store(cx)?.read(cx).collections();
        let view = collections.get::<HostView>(&HostView::key(host))?;
        let (direction, starting) = lifecycle_change(&view.state)?;
        Some(ProviderUi::changing_help(
            HostKind::of(view).provider(),
            direction,
            starting,
        ))
    })
}

/// A session question can survive a filter change or the start of environment deletion.
/// Give the same provider help on both suspension answers even when the row is gone.
fn suspend_refusal(host: i64, cx: &App) -> Option<&'static str> {
    let deleting = session::current_store(cx)
        .and_then(|store| deleting_on_host(host, store.read(cx).collections()));
    deleting
        .map(|state| state.help)
        .or_else(|| lifecycle_refusal(host, cx))
}

/// The Suspend or Stop and suspend question for `asked`, in `ui`'s words: titled "Suspend sandbox?" or "Stop and
/// suspend sandbox?", its line the question and the provider's Suspend help, its answer in the danger tier, and Cancel
/// saying what it keeps running (the old `Controls`' question).
///
/// It always opens from a background reply ([`begin_shown`]'s activity read), so a key meant for whatever was on
/// screen can arrive just as it opens. Focus therefore starts on Cancel (R-DJG9G), besides the wait every question
/// makes for the screen (R-45WFZ).
pub(crate) fn question(asked: &Asked, ui: ProviderUi) -> Question<Asked> {
    let stop = asked.verb == Verb::StopAndSuspend;
    let host = asked.host;
    let question = Question::new(
        ui.suspend_title(stop),
        Answer::new(
            if stop { "Stop and suspend" } else { "Suspend" },
            HoverHelp::tooltip(ui.suspend_action(asked.stops)),
            Tier::Danger,
        )
        .disabled_while(move |cx| suspend_refusal(host, cx)),
        asked.clone(),
    )
    .line(format!(
        "{}{}",
        ui.suspend_question(asked.stops),
        ui.suspend_help()
    ))
    .cancel_answer(Answer::new(
        "Cancel",
        HoverHelp::tooltip(ui.suspend_cancel(asked.stops)),
        Tier::Neutral,
    ))
    .starts_on_cancel()
    .keeps_focus_on_empty_click();
    match asked.work_warning {
        Some(warning) => question.line(warning),
        None => question,
    }
}

/// An anchored question has closed. Its session retains the reason if dispatch fails.
pub(crate) fn confirm(asked: Asked, _: &mut Window, cx: &mut App) {
    let _ = send(asked, cx);
}

/// A centered question can outlive its row. Settle every attempt at dispatch, before the
/// helm can reply, so a later failure never invites a second press on the same consent.
pub(crate) fn confirm_centered(asked: Asked, attempt: Attempt, _: &mut Window, cx: &mut App) {
    super::stop::finish_attempt(send(asked, cx), attempt, cx);
}

/// What an environment session's Stop question adds after the ordinary consequence, in `ui`'s words: what plain Stop
/// leaves running, and what Stop and suspend would do instead. Only name tabs the user saw.
pub(super) fn stop_note(ui: ProviderUi, target: StopTarget) -> String {
    let closed = target.resume_note();
    format!(
        "{} Stop and suspend pauses the remaining processes until you resume.{closed}",
        ui.stop_help()
    )
}

/// The Stop question's extra answer uses the same program snapshot as the primary answer. When the program has
/// already exited, the help describes closing the tabs and suspending the environment.
pub(super) fn stop_and_suspend_answer(target: StopTarget, host: i64, ui: ProviderUi) -> Answer {
    Answer::new(
        "Stop and suspend",
        HoverHelp::tooltip(ui.suspend_action(Some(target))),
        Tier::Danger,
    )
    .disabled_while(move |cx| suspend_refusal(host, cx))
}

/// Send `key`'s Stop and suspend of its environment on host `host` with `guard`, the preconditions its Stop question
/// froze: at once, with no activity read, since the user has just answered a question that said what it suspends, as
/// the old answer went.
pub(super) fn stop_and_suspend(
    key: &str,
    host: i64,
    guard: SessionStopRequest,
    cx: &mut App,
) -> Result<(), String> {
    send(
        Asked {
            key: key.to_owned(),
            host,
            verb: Verb::StopAndSuspend,
            guard,
            stops: None,
            work_warning: None,
        },
        cx,
    )
}

/// Resume `host` from `key`'s suspended card, with no question, as Resume always goes: for an environment session's own
/// host and for an ordinary host the card offers to resume alike.
pub(crate) fn resume(key: &str, host: i64, cx: &mut App) {
    let _ = send(
        Asked {
            key: key.to_owned(),
            host,
            verb: Verb::Resume,
            guard: SessionStopRequest::default(),
            stops: None,
            work_warning: None,
        },
        cx,
    );
}

/// The command `asked` sends: `POST /api/hosts/{id}/suspend` or `/resume` ([`suspend_command`], [`resume_command`]),
/// or `POST /api/sessions/{id}/stop-and-suspend` with the same guards as an ordinary Stop, including the displayed
/// failed run if any.
pub(super) fn command(asked: &Asked) -> Result<Command, PathError> {
    Ok(match asked.verb {
        Verb::Suspend => suspend_command(asked.host)?,
        Verb::Resume => resume_command(asked.host)?,
        Verb::StopAndSuspend => Command::new(
            Work::StopAndSuspend,
            Method::Post,
            ApiPath::api(&["sessions", &asked.key, "stop-and-suspend"])?,
            // Keep the Stop guards from the original question, including any failed run (R-5939G).
            Some(json!(asked.guard)),
            "POST /api/sessions/[session]/stop-and-suspend",
        ),
    })
}

/// Host `host`'s Suspend, `POST /api/hosts/{id}/suspend` with no body, as [`Work::Suspend`]: what a session's Suspend
/// sends, and the Hosts panel's too (`crate::hosts::lifecycle`), so the two cannot drift apart.
pub(crate) fn suspend_command(host: i64) -> Result<Command, PathError> {
    Ok(Command::new(
        Work::Suspend,
        Method::Post,
        ApiPath::api(&["hosts", &host.to_string(), "suspend"])?,
        None,
        "POST /api/hosts/[host]/suspend",
    ))
}

/// Host `host`'s Resume, `POST /api/hosts/{id}/resume` with no body, as [`Work::Resume`]: what a session's Resume
/// sends, and the Hosts panel's too (`crate::hosts::lifecycle`). The body stays empty, an untagged Resume whose late
/// failure the helm does not publish: these surfaces read the pushed host state instead. The launcher's wake sends its
/// own request-tagged Resume (`crate::launcher::launch::wake`), because it alone holds a draft on that Resume's outcome.
pub(crate) fn resume_command(host: i64) -> Result<Command, PathError> {
    Ok(Command::new(
        Work::Resume,
        Method::Post,
        ApiPath::api(&["hosts", &host.to_string(), "resume"])?,
        None,
        "POST /api/hosts/[host]/resume",
    ))
}

/// Leave `asked`'s session the line that says why its action went no further ([`bulk::leave_line`]).
fn explain(asked: &Asked, reason: &str, cx: &mut App) {
    let verb = asked.verb;
    bulk::leave_line(&asked.key, work(verb), verb.name(), reason, cx);
}

/// Say on `asked`'s session that its Suspend's question could not open ([`moved_on`]), unless choosing it again could
/// not work either. The caller already checked for deletion on the captured host. A session that was suspended or
/// stopped meanwhile needs no line, since the row shows that already.
fn could_not_ask(asked: &Asked, cx: &mut App) {
    if !of_key(&asked.key, cx).is_some_and(|env| env.resumable() || env.changing()) {
        explain(asked, &moved_on(asked.verb.name()), cx);
    }
}

/// Return success as soon as the operation store accepts the request. A centered question can retry only
/// a local refusal. Keep that reason on the session too, alongside any existing recovery or slow Delete notice.
/// The host check backs up the disabled answer, while the session key can become busy independently.
fn send(asked: Asked, cx: &mut App) -> Result<(), String> {
    let verb = asked.verb;
    let label = verb.name();
    let refusal = match verb {
        Verb::Resume => lifecycle_refusal(asked.host, cx),
        Verb::StopAndSuspend | Verb::Suspend => suspend_refusal(asked.host, cx),
    };
    if let Some(refusal) = refusal {
        explain(&asked, refusal, cx);
        return Err(format!(
            "{label} didn't start. {}.",
            refusal.trim_end_matches('.')
        ));
    }
    let command = command(&asked);
    let key = asked.key.clone();
    super::start_request(&OpKey::session(&key), command, cx, move |settled, cx| {
        settle(&asked, settled, cx)
    })
    .map_err(|refused| match refused {
        NotStarted::Busy(_) => {
            bulk::not_sent(&key, work(verb), label, refused, cx);
            format!("{label} didn't start because {}", NotStarted::BUSY_REASON)
        }
        NotStarted::Retired | NotStarted::Path(_) => {
            if matches!(refused, NotStarted::Path(_)) {
                tracing::warn!(
                    "an environment request whose ids cannot be path segments was not sent"
                );
            }
            let reason = format!("Farhelm couldn't send the {label} request.");
            if verb != Verb::Resume {
                bulk::leave_line(
                    &key,
                    work(verb),
                    label,
                    "Farhelm couldn't send the request.",
                    cx,
                );
            }
            reason
        }
    })
}

/// The store already holds an ordinary failure. Only helm markers distinguish a completed Stop from one whose
/// outcome is unknown. Check those first because the provider's own Suspend failure can also be a 504.
fn settle(asked: &Asked, settled: &Settled, cx: &mut App) {
    let Outcome::Refused(refusal) = &settled.outcome else {
        return;
    };
    let stop_and_suspend = asked.verb == Verb::StopAndSuspend;
    let recover = stop_and_suspend
        && (refusal.has(HelmMarker::StopAndSuspendSuspendFailed)
            || refusal.has(HelmMarker::StopAndSuspendCleanupIncomplete));
    if !recover
        && (refusal.status != CARRIES_ON
            || (stop_and_suspend && !refusal.has(HelmMarker::StopAndSuspendReplyBound)))
    {
        return;
    }
    let key = OpKey::session(&asked.key);
    // A host already suspended or deleting has settled the outcome, so no notice. The session list's own pass
    // (`forget_settled_notices`) would clear one recorded here too; checking first keeps it from ever being recorded.
    let show_notice = stop_and_suspend
        && !session::current_store(cx)
            .is_some_and(|store| suspend_settled(store.read(cx).collections(), asked.host));
    if let Some(operations) = session::current_operations(cx) {
        operations.update(cx, |operations, cx| {
            if show_notice && recover {
                operations.recover_suspend(&key, asked.host, refusal.words.clone(), cx);
            } else if show_notice {
                operations.notice(
                    &key,
                    Work::StopAndSuspend,
                    asked.host,
                    refusal.words.clone(),
                    cx,
                );
            } else {
                operations.forget(&key, cx);
            }
        });
    }
}

/// A suspended or deleting host supersedes both the Stop and suspend notice and the recovery offer.
/// A missing entry is inconclusive for these.
pub(super) fn suspend_settled(collections: &Collections, host: i64) -> bool {
    collections
        .get::<HostView>(&HostView::key(host))
        .is_some_and(|host| {
            matches!(
                host.state,
                HostStateView::Suspended { .. } | HostStateView::Deleting { .. }
            )
        })
}

/// Host evidence shared by the slow Delete notice and the band's remaining-session count.
/// The session and host can both stay listed after the provider confirms
/// the environment is gone. A failed registry read proves nothing.
pub(super) fn deleting_or_gone(collections: &Collections, host: i64) -> bool {
    match HostLookup::of(collections, host) {
        HostLookup::Absent => true,
        HostLookup::Known(host) => {
            matches!(host.state, HostStateView::Deleting { .. })
                || crate::hosts::identity::phase::missing_environment(host).is_some()
        }
        HostLookup::Pending | HostLookup::Failed => false,
    }
}

/// Suspension alone says nothing about a slow Delete. Check the session and host independently
/// so deletion of the environment can retire the notice even under a filter.
pub(super) fn delete_settled(collections: &Collections, key: &str, host: i64) -> bool {
    session::listing_proves_gone(collections, key) || deleting_or_gone(collections, host)
}

/// Retire lines on pushes even while their session is hidden. Otherwise removing a filter
/// or resuming from Hosts could bring back an obsolete notice.
pub(super) fn forget_settled_notices(cx: &mut App) {
    let (Some(store), Some(operations)) =
        (session::current_store(cx), session::current_operations(cx))
    else {
        return;
    };
    let collections = store.read(cx).collections();
    let settled: Vec<_> = operations
        .read(cx)
        .host_notices()
        .filter(|&(key, work, host)| match work {
            Work::EnvironmentDelete => delete_settled(collections, key, host),
            Work::StopAndSuspend => suspend_settled(collections, host),
            // No other host-scoped line ends on a push. outcome::forget_settled handles session waits.
            _ => false,
        })
        .map(|(key, _, _)| OpKey::session(key))
        .collect();
    if !settled.is_empty() {
        operations.update(cx, |operations, cx| {
            for key in settled {
                operations.forget(&key, cx);
            }
        });
    }
}

// ---- The activity read in flight -------------------------------------------------------------------------------------

/// The sessions whose activity read before a Suspend is out, under the current UI session: the old session claim was
/// held through the read, so while it is out the session's other commands are refused too ([`menu::refused`]) and a
/// second press reads nothing more. Kept app-wide like [`super::delete`]'s record of this window's Deletes.
#[derive(Default)]
struct Reading(PerSession<HashSet<String>>);

impl Global for Reading {}

/// Whether `key`'s activity read is out (see [`Reading`]).
pub(super) fn reading(key: &str, cx: &App) -> bool {
    cx.try_global::<Reading>()
        .and_then(|reading| reading.0.read(cx))
        .is_some_and(|keys| keys.contains(key))
}

/// Hold a session through its activity check. Callers must check [`reading`] before taking
/// a hold and release only their own keys, even if the selection changes during the read.
pub(super) fn set_reading(key: &str, on: bool, cx: &mut App) {
    cx.update_default_global::<Reading, _>(|reading, cx| {
        let keys = reading.0.current(cx);
        if on {
            keys.insert(key.to_owned());
        } else {
            keys.remove(key);
        }
    });
}
