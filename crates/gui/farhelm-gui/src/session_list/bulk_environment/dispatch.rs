//! One unordered request per admitted host. The first session owns the request in the operation store,
//! so even two independent batches on the same host keep their own completions. The other sessions
//! stay held until that one reply settles all the rows.

use std::collections::HashMap;
use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::{
    HostStopAndSuspendOutcome, HostStopAndSuspendRequest, HostStopResult, HostStopSessionTarget,
    HostSuspendOutcome,
};
use gpui::{App, Context};
use serde_json::json;

use crate::environment_ui::{CLEANUP_INCOMPLETE, STOP_FAILED, SUSPEND_FAILED};
use crate::host_text::HostText;
use crate::operations::{self, Command, HelmMarker, OpKey, Operations, Outcome, Tone, Work};
use crate::session;
use crate::session_list::environment::{self, CARRIES_ON, Verb};

const ROUTE: &str = "POST /api/hosts/[host]/stop-and-suspend";

/// Submit one nonempty group whose session keys the caller already holds. The batch counts this host
/// once, after all its keys are free. A UI reset drops the batch with the operations it was waiting on.
///
/// `along` are marked sessions of the same host that the user agreed to suspend too, but that the list has stopped
/// showing. The request reaches them through the host, without naming them. They are not held, so there is nothing to
/// release. As it goes out it clears their last line, and if it fails they get the
/// line the others get, for when the list shows them again (R-87FAP).
pub(super) fn send(
    verb: Verb,
    host: i64,
    targets: Vec<HostStopSessionTarget>,
    along: Vec<String>,
    done: impl FnOnce(&mut App) + Clone + 'static,
    cx: &mut App,
) {
    let ids: Rc<[String]> = targets.iter().map(|target| target.id.clone()).collect();
    let (Some(first), Some(store)) = (ids.first(), session::current_operations(cx)) else {
        cx.defer(done);
        return;
    };
    let owner = OpKey::session(first);
    let work = super::work(verb);
    let sent = ids.clone();
    let unsent = along.clone();
    let finished = done.clone();
    let started = store.update(cx, |operations, cx| {
        // No observer can see a free key between release and start in this update.
        operations.release(&owner, cx);
        let result = command(verb, host, targets)
            .map_err(operations::NotStarted::Path)
            .and_then(|command| {
                operations.start(&owner, command, cx, move |settled, cx| {
                    if let Some(store) = session::current_operations(cx) {
                        store.update(cx, |operations, cx| {
                            settle(host, work, &sent, &along, &settled.outcome, operations, cx);
                        });
                    }
                    finished(cx);
                })
            });
        // The request starts on behalf of the held siblings too. A hold alone keeps a
        // slow Delete or Stop and suspend outcome in case the request never goes out.
        for id in ids.iter().skip(1).chain(&unsent) {
            operations.forget(&OpKey::session(id), cx);
        }
        if let Err(error) = &result {
            tracing::warn!(?error, "could not start a held environment request");
            for id in ids.iter() {
                operations.release(&OpKey::session(id), cx);
            }
            for id in ids.iter().chain(&unsent) {
                operations.note(
                    &OpKey::session(id),
                    work,
                    HostText::from_host("Farhelm couldn't send the request. Try again."),
                    cx,
                );
            }
        }
        result.is_ok()
    });
    if !started {
        // The caller may still be updating the session list that owns the batch.
        cx.defer(done);
    }
}

/// Suspend and Resume are the same untagged requests a single session sends. Only Stop and suspend
/// carries a body, with the guards frozen by the question or press.
fn command(
    verb: Verb,
    host: i64,
    sessions: Vec<HostStopSessionTarget>,
) -> Result<Command, PathError> {
    match verb {
        Verb::Suspend => environment::suspend_command(host),
        Verb::Resume => environment::resume_command(host),
        Verb::StopAndSuspend => Ok(Command::new(
            Work::StopAndSuspend,
            Method::Post,
            ApiPath::api(&["hosts", &host.to_string(), "stop-and-suspend"])?,
            Some(json!(HostStopAndSuspendRequest { sessions })),
            ROUTE,
        )),
    }
}

/// The operation store has settled only the first key. Apply the route's outcome to all submitted keys,
/// including that one, without consulting the current listing or accepting keys supplied by the reply. The sessions
/// `along` were not submitted and hear only of a refusal.
fn settle(
    host: i64,
    work: Work,
    ids: &[String],
    along: &[String],
    outcome: &Outcome,
    operations: &mut Operations,
    cx: &mut Context<Operations>,
) {
    // A push can settle the host before its reply arrives. A session's Stop failure still matters
    // then, but the user no longer needs a deadline notice or a Suspend button.
    let host_settled = work == Work::StopAndSuspend
        && session::current_store(cx)
            .is_some_and(|store| environment::suspend_settled(store.read(cx).collections(), host));
    let grouped = match outcome {
        Outcome::Done(body) if work == Work::StopAndSuspend => Some(
            operations::decode::<HostStopAndSuspendOutcome>(Ok(body.clone()), ROUTE)
                .and_then(|reply| Group::checked(ids, reply)),
        ),
        _ => None,
    };
    for id in ids {
        let key = OpKey::session(id);
        operations.release(&key, cx);
        match outcome {
            Outcome::Refused(error)
                if error.status == CARRIES_ON && work != Work::StopAndSuspend =>
            {
                // Suspend and Resume carry on after the bound. The pushed phase shows the result.
                operations.forget(&key, cx);
            }
            Outcome::Refused(error)
                if error.status == CARRIES_ON
                    && error.has(HelmMarker::StopAndSuspendReplyBound) =>
            {
                if host_settled {
                    operations.forget(&key, cx);
                } else {
                    operations.notice(&key, work, host, error.words.clone(), cx);
                }
            }
            Outcome::Refused(error) => operations.note_duplicate(
                &key,
                work,
                error.words.clone(),
                error.duplicate_identity.clone(),
                cx,
            ),
            Outcome::Done(_) | Outcome::Accepted(_) => match &grouped {
                Some(Ok(group)) => group.record(id, &key, host, host_settled, operations, cx),
                Some(Err(error)) => operations.note(&key, work, error.clone(), cx),
                None => operations.forget(&key, cx),
            },
        }
    }
    if let Outcome::Refused(error) = outcome
        && error.status != CARRIES_ON
    {
        for id in along {
            operations.note_duplicate(
                &OpKey::session(id),
                work,
                error.words.clone(),
                error.duplicate_identity.clone(),
                cx,
            );
        }
    }
}

/// Stop failures are local to a session. The decision to withhold Suspend and whether to offer recovery
/// apply to every successful Stop on the host.
struct Group {
    sessions: HashMap<String, HostStopResult>,
    suspend: HostSuspendOutcome,
}

impl Group {
    /// Match by canonical id, independent of reply order. A missing, duplicate or foreign result can't
    /// authorize a recovery button, even if the reply claims every Stop succeeded.
    fn checked(ids: &[String], reply: HostStopAndSuspendOutcome) -> Result<Self, HostText> {
        let count = reply.sessions.len();
        let sessions: HashMap<_, _> = reply
            .sessions
            .into_iter()
            .map(|entry| (entry.id, entry.result))
            .collect();
        if count != ids.len() || !ids.iter().all(|id| sessions.contains_key(id)) {
            return Err(HostText::from_host(
                "The helm returned results for a different set of sessions. Check the sessions before trying again.",
            ));
        }
        Ok(Self {
            sessions,
            suspend: reply.suspend,
        })
    }

    /// Only the session whose Stop failed gets the Stop prefix. A cleanup notice stays visible on its
    /// own row even when a different session failed to stop and ruled out Suspend recovery for everyone.
    fn record(
        &self,
        id: &str,
        key: &OpKey,
        host: i64,
        host_settled: bool,
        operations: &mut Operations,
        cx: &mut Context<Operations>,
    ) {
        let notice = match &self.sessions[id] {
            HostStopResult::Stopped { notice } => notice.as_deref(),
            HostStopResult::Failed {
                error,
                duplicate_identity,
            } => {
                return operations.note_duplicate(
                    key,
                    Work::StopAndSuspend,
                    HostText::from_host(error.as_str()),
                    duplicate_identity.clone(),
                    cx,
                );
            }
        };
        if host_settled {
            // A push can beat this reply. The host no longer needs recovery, but the
            // user hasn't yet seen which tabs the supervisor couldn't close.
            if let Some(notice) = notice {
                return operations.grouped_stop_line(
                    key,
                    HostText::from_host(notice),
                    None,
                    Tone::UnprefixedDanger,
                    cx,
                );
            }
            return operations.forget(key, cx);
        }
        let (tone, reason, detail) = match &self.suspend {
            HostSuspendOutcome::Suspended => return operations.forget(key, cx),
            HostSuspendOutcome::SkippedStopFailed => (Tone::Notice { host }, STOP_FAILED, notice),
            HostSuspendOutcome::SkippedCleanupIncomplete => {
                (Tone::RecoverSuspend { host }, CLEANUP_INCOMPLETE, notice)
            }
            HostSuspendOutcome::Failed { error } => (
                Tone::RecoverSuspend { host },
                SUSPEND_FAILED,
                Some(error.as_str()),
            ),
        };
        operations.grouped_stop_line(
            key,
            HostText::from_host(reason),
            detail.map(HostText::from_host),
            tone,
            cx,
        );
    }
}
