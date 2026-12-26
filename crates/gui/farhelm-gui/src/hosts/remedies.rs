//! The host menu's connection remedies: Retry, which tries a host's connection again now, and Adopt, which accepts the
//! identity a reinstalled or replaced host reports.
//!
//! The menu's Adopt help and the mismatch remedy say what adopting resets with the same words, by kind of host
//! ([`super::identity::phase::adopting_resets`]; R-NEN0F, R-NQMYN).
//! A duplicate gets the separate Retry remedy (R-JWFRY). Ported from the
//! old app's `on_retry` and `on_adopt` (`hosts.rs`) and `retry_host` and `adopt_host` (`api.rs`), at reference commit
//! `24bc0580`. Here's the TLDR of its rules:
//!
//! - **No question.** Neither asks first, as in the old menu: Retry is one more connection attempt (or, for a retired
//!   entry, a fresh connection actor), and Adopt names its identity on the menu item the user chose. Fixing the
//!   destination instead is the host settings dialog's destination field, which the menu's Settings opens.
//! - **The identity shown.** Adopt sends the identity the menu shows, which it froze when it opened ([`adopt`]'s
//!   `reported`), never one read again at the click: the helm refuses an approval of an identity the host no longer
//!   reports, so a re-probe between the menu and the click becomes a refusal the user answers by looking again, not the
//!   silent adoption of a third install.
//! - **The request** is the operation store's work under the host's key ([`Work::RetryHost`], [`Work::AdoptHost`]); the
//!   helm answers at once, without waiting on the host, and its outcome is the pushed host list.
//! - **Retry on a failed deletion.** On a host whose machine's deletion failed (a sandbox or container shown "Deleting
//!   failed"), Retry deletes it again rather than reconnecting, as the old Retry did:
//!   `POST /api/hosts/{id}/retry-delete`, chosen by the phase the control was drawn for. A press that finds the host
//!   in another phase does nothing ([`retry`]): one meant as a reconnect must not destroy the machine, nor the reverse.
//!   That attempt can wait on the provider for longer than the UI channel allows, so the helm answers at its reply
//!   bound that the deletion carries on. That 504 ([`CARRIES_ON`]) is no refusal: it opens nothing and its record is
//!   dropped, and the pushed hosts list shows the deletion and how it ends.
//! - **A refusal** opens the host refusal dialog ([`super::refusal`], "Retry host" or "Adopt host") through the mark of
//!   the press, and is then dropped from the store's record under the host's key; one that opened no dialog (the user
//!   moved on) stays under the row, which opens for it, and gets a window notice while Hosts is closed.
//! - **During a launch.** Both refuse to start while a session launch is in flight ([`super::launch_in_flight`]),
//!   saying "Retry <name>: not started, …" or "Adopt <name>: not started, …" on the Hosts panel's line, as the old
//!   app's page-wide lock held both. Adopt changes the registry's entry, which every host registry change waits for;
//!   Retry changes none, but on a connected host it drops the connection, which can cut short a launch's create still
//!   waiting on that host (decided by the migration's settings-and-hosts area on 2026-11-15). The line is the latest
//!   remedy refused; it ends when that remedy starts on any host, when the other is refused in its place, when Add host
//!   opens, or on a reset, and other host work starting leaves it standing. While Hosts is closed a window notice leads
//!   to it. Sign in with no question open sends Retry too, and is drawn unavailable with the reason meanwhile
//!   ([`crate::sign_in`], R-9ZQ3Y), so only a press on a frame drawn before the launch started ends on that line.

#[cfg(test)]
mod tests;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::ui_channel::{HostStateView, HostView};
use gpui::{AnyWindowHandle, App, Window};
use serde_json::json;

use super::identity::display_name;
use super::listed;
use super::refusal;
use super::status::{self, About};
use crate::focus::Mark;
use crate::host_text::HostSentence;
use crate::operations::{Command, OpKey, Outcome, Work};
use crate::session;
use crate::session_list::environment::CARRIES_ON;

/// Which of the two remedies, without what it carries: what tells the Hosts panel's "not started" lines of the two
/// apart, so a start of one clears only its own (`super::setup::remedy_not_started`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Retry,
    Adopt,
    TakeOver,
}

/// The installation and incumbent shown when a Take over control was
/// drawn. The helm rejects a stale answer for either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TakeoverTarget {
    host_identity: String,
    owner_revision: String,
    pub(super) owner_tag: String,
}

impl TakeoverTarget {
    pub(super) fn of(state: &HostStateView) -> Option<Self> {
        let HostStateView::OwnedElsewhere {
            host_identity,
            owner,
            ..
        } = state
        else {
            return None;
        };
        Some(Self {
            host_identity: host_identity.clone(),
            owner_revision: owner.owner_revision.clone(),
            owner_tag: owner.tag.clone(),
        })
    }
}

/// A connection remedy holds the parameters the user approved.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Remedy {
    Retry,
    /// Adopt the identity the menu showed, raw, as the helm compares it.
    Adopt(String),
    TakeOver(TakeoverTarget),
    /// Delete again a machine whose deletion failed: Retry on a host in that phase ([`retry`]).
    DeleteAgain,
}

impl Remedy {
    /// The command for host `host`: `POST /api/hosts/{id}/retry` without a body, or `POST /api/hosts/{id}/adopt` naming
    /// the identity approved.
    fn command(&self, host: i64) -> Result<Command, PathError> {
        let key = HostView::key(host);
        Ok(match self {
            Remedy::Retry => Command::new(
                Work::RetryHost,
                Method::Post,
                ApiPath::api(&["hosts", &key, "retry"])?,
                None,
                "POST /api/hosts/[host]/retry",
            ),
            Remedy::Adopt(reported) => Command::new(
                Work::AdoptHost,
                Method::Post,
                ApiPath::api(&["hosts", &key, "adopt"])?,
                Some(json!({ "reported": reported })),
                "POST /api/hosts/[host]/adopt",
            ),
            Remedy::TakeOver(target) => Command::new(
                Work::TakeOverHost { registers: false },
                Method::Post,
                ApiPath::api(&["hosts", &key, "take-over"])?,
                Some(json!({
                    "host_identity": target.host_identity,
                    "owner_revision": target.owner_revision,
                })),
                "POST /api/hosts/[host]/take-over",
            ),
            Remedy::DeleteAgain => Command::new(
                Work::RetryHost,
                Method::Post,
                ApiPath::api(&["hosts", &key, "retry-delete"])?,
                None,
                "POST /api/hosts/[host]/retry-delete",
            ),
        })
    }

    /// The refusal dialog's title action, the old dialog's words.
    fn action(&self) -> &'static str {
        match self {
            Remedy::Retry | Remedy::DeleteAgain => "Retry host",
            Remedy::Adopt(_) => "Adopt host",
            Remedy::TakeOver(_) => "Take over host",
        }
    }

    /// Which remedy this is, without its identity: the tag of the Hosts panel's line for it not started
    /// (`super::setup::remedy_not_started`).
    fn kind(&self) -> Action {
        match self {
            Remedy::Retry | Remedy::DeleteAgain => Action::Retry,
            Remedy::Adopt(_) => Action::Adopt,
            Remedy::TakeOver(_) => Action::TakeOver,
        }
    }

    /// The verb the Hosts panel's line names a remedy not started by.
    fn verb(&self) -> &'static str {
        match self {
            Remedy::Retry | Remedy::DeleteAgain => "Retry",
            Remedy::Adopt(_) => "Adopt",
            Remedy::TakeOver(_) => "Take over",
        }
    }

    /// The id of the Hosts panel's line for this remedy not started.
    fn line_id(&self) -> &'static str {
        match self {
            Remedy::Retry | Remedy::DeleteAgain => "hosts-retry-not-started",
            Remedy::Adopt(_) => "hosts-adopt-not-started",
            Remedy::TakeOver(_) => "hosts-take-over-not-started",
        }
    }
}

/// The host menu's Retry for `host`, pressed with `mark` taken in its handler: a connection retry, or on a host whose
/// machine's deletion failed, that deletion again. `drawn_deleting` says which of the two the pressed control was drawn
/// as ([`deletes_again`] of the host it showed). When that is no longer what Retry would do, because a deletion failed,
/// started or started again meanwhile, nothing is sent and nothing is said: the user chose something this press can no
/// longer do, and the host's row already shows its new phase (R-G9KB0). While a session launch is in flight it sends
/// nothing either, and the Hosts panel's line says why.
pub(crate) fn retry(
    host: i64,
    drawn_deleting: bool,
    mark: Mark,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let still_offered = listed(host, cx).is_none_or(|view| match view.state {
        // A deletion under way offers no Retry of either kind.
        HostStateView::Deleting { failure: None } => false,
        state => deletes_again(&state) == drawn_deleting,
    });
    if !still_offered {
        return false;
    }
    let remedy = if drawn_deleting {
        Remedy::DeleteAgain
    } else {
        Remedy::Retry
    };
    send(host, remedy, mark, window.window_handle(), cx)
}

/// Whether Retry on a host in `state` deletes its machine again rather than retrying its connection: the host shows a
/// failed deletion, the one phase in which the helm destroys a sealed machine again without a fresh question.
pub(super) fn deletes_again(state: &HostStateView) -> bool {
    matches!(state, HostStateView::Deleting { failure: Some(_) })
}

/// The host menu's Adopt for `host`, approving `reported`, the identity the menu item showed, pressed with `mark`
/// taken in its handler. While a session launch is in flight it sends nothing and the Hosts panel's line says why.
pub(super) fn adopt(host: i64, reported: String, mark: Mark, window: &mut Window, cx: &mut App) {
    send(
        host,
        Remedy::Adopt(reported),
        mark,
        window.window_handle(),
        cx,
    );
}

/// Retry with the ownership approval shown by the row or its menu.
pub(super) fn take_over(
    host: i64,
    target: TakeoverTarget,
    mark: Mark,
    window: &mut Window,
    cx: &mut App,
) {
    send(
        host,
        Remedy::TakeOver(target),
        mark,
        window.window_handle(),
        cx,
    );
}

/// Send `remedy` for `host` under the host's key (the module docs), unless a session launch is in flight, when the
/// Hosts panel's line says it was not started. A press that meets other work on the key sends and records nothing: the
/// menu offers both only on an idle host, and Sign in is unavailable on a busy one (R-9ZQ3Y), so only a press racing a
/// frame gets there. True means the request was queued, so a caller may wait for this host's sign-in question.
fn send(host: i64, remedy: Remedy, mark: Mark, window: AnyWindowHandle, cx: &mut App) -> bool {
    status::command_chosen(host, cx);
    if super::launch_in_flight(cx) {
        if let Some(view) = listed(host, cx) {
            let line = HostSentence::new(remedy.line_id())
                .text(format!("{} ", remedy.verb()))
                .host(&display_name(&view))
                .text(format!(": {}", super::LAUNCH_IN_FLIGHT));
            super::setup::remedy_not_started(remedy.kind(), host, line, cx);
        }
        return false;
    }
    let Some(operations) = session::current_operations(cx) else {
        return false;
    };
    let command = match remedy.command(host) {
        Ok(command) => command,
        Err(error) => {
            tracing::debug!(?error, "host remedy not built");
            return false;
        }
    };
    let key = OpKey::host(&HostView::key(host));
    let refused_key = key.clone();
    let kind = remedy.kind();
    // Only the repeated deletion runs on after its reply. The helm answers the other remedies without waiting on the
    // host, so a 504 to one of them would be a failure like any other.
    let can_carry_on = matches!(remedy, Remedy::DeleteAgain);
    let started = operations.update(cx, |operations, cx| {
        operations.start(&key, command, cx, move |settled, cx| {
            let Outcome::Refused(refusal) = &settled.outcome else {
                return;
            };
            if can_carry_on && refusal.status == CARRIES_ON {
                // The deletion carries on past the bound: the pushed phase shows it, not a failure.
                if let Some(operations) = session::current_operations(cx) {
                    operations.update(cx, |operations, cx| operations.forget(&refused_key, cx));
                }
                return;
            }
            if !refusal::show_and_forget(
                host,
                remedy.action(),
                refusal,
                &refused_key,
                &mark,
                window,
                cx,
            ) {
                status::announce(About::Host(host), cx);
            }
        })
    });
    match started {
        // A line saying this remedy was not started is over now that one has; the other remedy's line stays.
        Ok(()) => {
            super::setup::forget_remedy_not_started(kind, cx);
            true
        }
        Err(not_started) => {
            tracing::debug!(?not_started, "host remedy not sent");
            false
        }
    }
}
