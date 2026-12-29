//! The host menu's connection remedies. Retry reconnects, Adopt accepts a different installation's
//! identity and Take over transfers control of the same installation from another Farhelm.
//!
//! The Adopt question, menu help and mismatch remedy say what adopting resets with the same words, by kind of host
//! ([`super::identity::phase::adopting_resets`]; R-NEN0F, R-NQMYN).
//! A duplicate gets the separate Retry remedy (R-JWFRY). Ported from the
//! old app's `on_retry` and `on_adopt` (`hosts.rs`) and `retry_host` and `adopt_host` (`api.rs`), at reference commit
//! `24bc0580`. Here's the TLDR of its rules:
//!
//! - **Take over** asks the same question as Add. Its answer sends the installation and
//!   ownership revision captured when the menu opened.
//! - **The identity shown.** Retry acts immediately. Adopt asks first and only sends the identity the menu froze
//!   when it opened. The helm refuses an approval of an identity the host no longer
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
//! - **A refusal** stays in the Adopt or Take over question. Without a question it opens the host refusal dialog
//!   through the mark of the press, and is then dropped from the store's record under the host's key; one that opened no dialog (the user
//!   moved on) stays under the row, which opens for it, and gets a window notice while Hosts is closed.
//! - **During a launch.** Retry and Adopt refuse to start while a session launch is in flight ([`super::launch_in_flight`]),
//!   saying "Retry <name>: not started, …" or "Adopt <name>: not started, …" on the Hosts panel's line, as the old
//!   app's page-wide lock held both. An open Adopt or Take over question shows the refusal itself.
//!   Adopt changes the registry's entry, which every host registry change waits for;
//!   Retry changes none, but on a connected host it drops the connection, which can cut short a launch's create still
//!   waiting on that host (decided by the migration's settings-and-hosts area on 2026-11-15). The line is the latest
//!   remedy refused; it ends when that remedy starts on any host, when the other is refused in its place, when Add host
//!   opens, or on a reset, and other host work starting leaves it standing. While Hosts is closed a window notice leads
//!   to it. Sign in with no question open sends Retry too, and is drawn unavailable with the reason meanwhile
//!   ([`crate::sign_in`], R-9ZQ3Y), so only a press on a frame drawn before the launch started ends on that line.

#[cfg(test)]
mod tests;

use std::cell::Cell;
use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::ui_channel::{HostStateView, HostView};
use gpui::{AnyWindowHandle, App, FocusHandle, Window};
use serde_json::json;

use super::add::TakeoverCredentials;
use super::identity::{display_name, phase};
use super::listed;
use super::offers::HostKind;
use super::refusal;
use super::status::{self, About};
use crate::components::{HoverHelp, Tier};
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText, sentence_gap};
use crate::layers::Subject;
use crate::operations::{Command, NotStarted, OpKey, Outcome, Work};
use crate::prompt::{self, Answer, Attempt, Question};
use crate::session;
use crate::session_list::environment::CARRIES_ON;

/// Starting a remedy clears only its own "not started" line on the Hosts panel.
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
    pub(super) owner: farhelm_proto::HelmOwnerRefusal,
    name: crate::host_text::HostText,
    credentials: TakeoverCredentials,
}

impl TakeoverTarget {
    pub(super) fn of(view: &HostView) -> Option<Self> {
        let HostStateView::OwnedElsewhere {
            host_identity,
            owner,
            ..
        } = &view.state
        else {
            return None;
        };
        Some(Self {
            host_identity: host_identity.clone(),
            owner: owner.clone(),
            name: display_name(view),
            credentials: if view.is_local() {
                TakeoverCredentials::Local
            } else {
                TakeoverCredentials::Listed
            },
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
                    "owner_revision": target.owner.owner_revision,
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

    /// The remedy as the end of "Can't ..." or "Couldn't ...", for a refusal inside a question about this host.
    fn on_this_host(&self) -> &'static str {
        match self {
            Remedy::Retry | Remedy::DeleteAgain => "retry this host",
            Remedy::Adopt(_) => "adopt this host",
            Remedy::TakeOver(_) => "take over this host",
        }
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

/// The host menu's Retry and the session card's Try now, with `mark` taken in the handler.
/// Both retry the connection. On a machine whose deletion failed, the menu retries the deletion instead.
/// `drawn_deleting` says which action the user saw ([`deletes_again`] of the host it showed).
/// When that is no longer what Retry would do, because a deletion failed,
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
    // The menu and card check provisioning themselves. Sign in uses this
    // path too and may be needed for a provisioning run to finish.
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
    send(host, remedy, None, mark, window.window_handle(), cx)
}

/// Whether Retry on a host in `state` deletes its machine again rather than retrying its connection: the host shows a
/// failed deletion, the one phase in which the helm destroys a sealed machine again without a fresh question.
pub(super) fn deletes_again(state: &HostStateView) -> bool {
    matches!(state, HostStateView::Deleting { failure: Some(_) })
}

/// Ask about the mismatch the menu showed. A push may already name a third installation.
/// Keep the raw reported ID for the helm's comparison and use the strict spelling of both IDs for the user.
pub(super) fn adopt(
    view: &HostView,
    opener: &FocusHandle,
    mark: Mark,
    window: &mut Window,
    cx: &mut App,
) {
    let HostStateView::IdentityMismatch { recorded, reported } = &view.state else {
        return;
    };
    let host = view.id;
    status::command_chosen(host, cx);
    let remedy = Remedy::Adopt(reported.clone());
    if super::launch_in_flight(cx) {
        report_launch_hold(host, &remedy, cx);
        return;
    }
    let Some(store) = session::current_store(cx) else {
        return;
    };
    let key = HostView::key(host);
    let subject = Subject::when(store, move |store, _| super::settings::gone(store, &key));
    let kind = HostKind::of(view);
    let title = HostSentence::new("host-adopt-title")
        .text("Adopt host · ")
        .host(&display_name(view));
    let answer = Answer::new(
        "Adopt",
        HoverHelp::tooltip("Accept the new host ID and reset this host's settings"),
        Tier::Danger,
    );
    let mut question = Question::new(title, answer, remedy)
        .line(
            HostSentence::new("host-adopt-recorded")
                .text("Previous host ID: ")
                .mono(&HostText::identity(recorded.as_str())),
        )
        .line(
            HostSentence::new("host-adopt-reported")
                .text("New host ID: ")
                .mono(&HostText::identity(reported.as_str())),
        )
        .line(HostSentence::new("host-adopt-sessions").text(phase::ADOPT_SESSIONS))
        .line(HostSentence::new("host-adopt-settings").text(phase::adopting_resets(kind)))
        .scroll_stop("What changes when you adopt this host")
        .starts_on_cancel()
        .keeps_focus_on_empty_click();
    if kind.edits_destination() {
        let opener = opener.clone();
        let settings = Answer::new(
            "Open Host settings",
            HoverHelp::tooltip("Fix this host's SSH destination without adopting the new ID"),
            Tier::Neutral,
        )
        .disabled_while(move |cx| {
            super::settings::busy(host, cx).then_some(super::HOST_WORK_PENDING)
        });
        question = question
            .line("If you expected a new ID after a reinstall, choose Adopt. If this address now reaches the wrong machine, correct the SSH destination in Host settings.")
            .alternative(settings, move |_, window, cx| {
                let _ = super::settings::open_settings(host, &opener, &Mark::take(cx), window, cx);
            });
    }
    prompt::ask_fallible(
        question,
        Some(subject),
        &mark,
        move |remedy, attempt, window, cx| {
            send(
                host,
                remedy,
                Some(attempt),
                Mark::take(cx),
                window.window_handle(),
                cx,
            );
        },
        window,
        cx,
    );
}

/// Confirm the owner named by the menu. The helm checks the original revision,
/// so an ownership change during either the menu or the question cannot inherit consent.
pub(super) fn take_over(
    host: i64,
    target: TakeoverTarget,
    mark: Mark,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(store) = session::current_store(cx) else {
        return;
    };
    let key = HostView::key(host);
    let subject = Subject::when(store, move |store, _| super::settings::gone(store, &key));
    let question =
        super::add::takeover_question(&target.name, &target.owner, target.credentials, cx);
    prompt::ask_fallible(
        question,
        Some(subject),
        &mark,
        move |(), attempt, window, cx| {
            send(
                host,
                Remedy::TakeOver(target.clone()),
                Some(attempt),
                Mark::take(cx),
                window.window_handle(),
                cx,
            );
        },
        window,
        cx,
    );
}

/// A menu press can race the frame that greys out a command during a launch.
/// Until a question opens, the Hosts panel owns the explanation.
fn report_launch_hold(host: i64, remedy: &Remedy, cx: &mut App) {
    if let Some(view) = listed(host, cx) {
        let line = HostSentence::new(remedy.line_id())
            .text(format!("{} ", remedy.verb()))
            .host(&display_name(&view))
            .text(format!(": {}", super::LAUNCH_IN_FLIGHT));
        super::setup::remedy_not_started(remedy.kind(), host, line, cx);
    }
}

/// Send under the host's key. True means the request was queued, so a caller may wait for sign-in.
/// If a question is open, it owns every failure, including a launch or busy host that prevents submission.
fn send(
    host: i64,
    remedy: Remedy,
    attempt: Option<Attempt>,
    mark: Mark,
    window: AnyWindowHandle,
    cx: &mut App,
) -> bool {
    status::command_chosen(host, cx);
    if super::launch_in_flight(cx) {
        if let Some(attempt) = attempt {
            attempt.failed(
                format!(
                    "Can't {} while a session is launching. Try again once it finishes.",
                    remedy.on_this_host()
                ),
                cx,
            );
        } else {
            report_launch_hold(host, &remedy, cx);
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
            if let Some(attempt) = attempt {
                attempt.failed(
                    format!("Couldn't {}. Cancel and try again.", remedy.on_this_host()),
                    cx,
                );
            }
            return false;
        }
    };
    let key = OpKey::host(&HostView::key(host));
    let refused_key = key.clone();
    let kind = remedy.kind();
    // Only the repeated deletion runs on after its reply. The helm answers the other remedies without waiting on the
    // host, so a 504 to one of them would be a failure like any other.
    let can_carry_on = matches!(remedy, Remedy::DeleteAgain);
    // A busy key rejects the command without running its completion. In that case the caller
    // still needs the attempt to release the question's answers.
    let attempt = Rc::new(Cell::new(attempt));
    let settling = Rc::clone(&attempt);
    let started = operations.update(cx, |operations, cx| {
        operations.start(&key, command, cx, move |settled, cx| {
            let attempt = settling.take();
            let Outcome::Refused(refusal) = &settled.outcome else {
                if let Some(attempt) = attempt {
                    attempt.succeeded(cx);
                }
                return;
            };
            // The question shows its own refusal. A repeated deletion that carries on is reported
            // by the pushed phase. Neither belongs in a second dialog or under the row.
            if attempt.is_some() || (can_carry_on && refusal.status == CARRIES_ON) {
                if let Some(attempt) = attempt {
                    // The question keeps the ID or owner it named, so trying again here can't succeed once that has
                    // changed.
                    let (reason, advice) = if matches!(remedy, Remedy::Adopt(_)) {
                        (
                            HostSentence::new("host-adopt-refused").text("Couldn't adopt this host: "),
                            "If the host ID or state changed, cancel and reopen the host menu.",
                        )
                    } else {
                        (
                            HostSentence::new("host-refusal-reason")
                                .text("Couldn't take over this host: "),
                            "If the host's owner or state changed, cancel and reopen the host menu.",
                        )
                    };
                    let reason = reason
                        .host(&refusal.words)
                        .text(sentence_gap(&refusal.words))
                        .text(advice);
                    attempt.failed(reason, cx);
                }
                if let Some(operations) = session::current_operations(cx) {
                    operations.update(cx, |operations, cx| operations.forget(&refused_key, cx));
                }
                return;
            }
            if refusal::show_and_forget(
                host,
                remedy.action(),
                refusal,
                &refused_key,
                &mark,
                window,
                cx,
            )
            .is_none()
            {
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
            if let Some(attempt) = attempt.take() {
                attempt.failed(format!("Not started: {}", NotStarted::BUSY_REASON), cx);
            }
            false
        }
    }
}
