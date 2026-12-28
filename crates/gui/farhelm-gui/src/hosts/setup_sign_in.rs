//! A pending setup sign-in holds the initiating host operation while SSH asks its questions. The hold leaves
//! the UI channel free to send answers and ends on the helm's socket check, a reset, or dismissal.
//!
//! Setup, Update and Uninstall planning wait through [`plan`]. Add host and the address change of a container host
//! ([`super::settings`]) show the question themselves, so they use [`Waiting`] directly.

use std::cell::Cell;
use std::time::Duration;

use farhelm_proto::provisioning::RunAccepted;
use farhelm_proto::ui_channel::{
    ApiPath, Method, PendingSshSignIn, SshQuestion, SshSignInCompletion, SshSignInOutcome,
};
use gpui::{AnyWindowHandle, App, AppContext as _, Context, Entity, Subscription};

use crate::focus::Mark;
use crate::host_text::HostText;
use crate::operations::{Command, NotStarted, OpKey, Operations, Outcome, Settled, Work};
use crate::sign_in_form::Handoff;
use crate::{session, ticker};

type Completion = Box<dyn FnOnce(Result<(), HostText>, Mark, &mut App)>;

/// What a caller of [`plan`] runs once its planning request has its first answer of any kind. Boxed because `plan`
/// calls itself for the replay: a type parameter would name a new type in each call without end.
pub(super) type FirstAnswer = Box<dyn FnOnce(&mut App)>;

/// The helm grants each question two minutes. Also bound a wait after a missing completion, allowing time for the initial
/// launch, for SSH to finish after a late answer (R-CGPVE) and for the final socket check. A new question renews this
/// local inactivity bound. Ending the wait too early would drop the helm's real result.
pub(super) const ABANDON_AFTER: Duration = Duration::from_secs(165);

/// Only planning routes and a container host's address change use this 202 shape. Accepted setup and update runs have
/// a different reply.
pub(super) fn pending(outcome: &Outcome) -> Option<PendingSshSignIn> {
    let Outcome::Accepted(Some(body)) = outcome else {
        return None;
    };
    serde::Deserialize::deserialize(body).ok()
}

/// A dismissed Add dialog, or an address the user gave up on in Host settings, has no place for a later question.
/// Cancel by the pending reply's attempt id.
pub(super) fn cancel_draft(attempt: &str, cx: &mut App) {
    if let Ok(path) = ApiPath::api(&["ssh-sign-in-drafts", attempt, "cancel"]) {
        crate::operations::send(
            Method::Post,
            path,
            None,
            "Cancel SSH sign-in",
            cx,
            |_, _| {},
        );
    }
}

/// Add and Re-run both probe. Only the caller knows whether dropping its continuation would
/// leave a dialog waiting for the result of a save.
pub(super) enum Caller {
    Dialog,
    Plan,
}

/// A dialog or window owns the continuation. The held key belongs to the operation store that accepted the
/// request. On reset we drop the continuation, even if an identical host key exists in the replacement store.
pub(crate) struct Waiting {
    caller: Caller,
    attempt: String,
    operations: Entity<Operations>,
    key: OpKey,
    complete: Option<Completion>,
    mark: Mark,
    pending_sends: Cell<usize>,
    /// Ready ends the SSH deadline even when a command reply still owns the operation key.
    ready: bool,
    question: Option<String>,
    deadline: Option<ticker::Deadline>,
    _watch: session::ObservingCurrent,
    _operation_watch: Subscription,
    _release: Subscription,
}

impl Waiting {
    /// A planning request ends silently on confirmed cancellation. Dialogs always need their
    /// callback, even when another save made the typed address match a registered route.
    pub(super) fn start(
        caller: Caller,
        attempt: String,
        key: OpKey,
        work: Work,
        mark: Mark,
        complete: impl FnOnce(Result<(), HostText>, Mark, &mut App) + 'static,
        cx: &mut App,
    ) -> Option<Entity<Self>> {
        let operations = session::current_operations(cx)?;
        operations
            .update(cx, |operations, cx| {
                operations.hold_setup_sign_in(&key, work, cx)
            })
            .ok()?;
        Some(cx.new(|cx| {
            let watch =
                session::observe_current(cx, |waiting: &mut Waiting, cx| waiting.changed(cx));
            let operation_watch = cx.observe(&operations, |waiting: &mut Waiting, _, cx| {
                waiting.changed(cx);
            });
            let release = cx.on_release(|waiting: &mut Waiting, cx| waiting.release(cx));
            let mut waiting = Self {
                caller,
                attempt,
                operations,
                key,
                complete: Some(Box::new(complete)),
                mark,
                pending_sends: Cell::new(0),
                ready: false,
                question: None,
                deadline: None,
                _watch: watch,
                _operation_watch: operation_watch,
                _release: release,
            };
            waiting.restart_deadline(cx);
            waiting
        }))
    }

    pub(crate) fn active(&self) -> bool {
        self.complete.is_some()
    }

    /// The initiating action's mark, refreshed by receipts for answers sent from the focused field.
    pub(crate) fn mark(&self) -> Mark {
        self.mark
    }

    /// A successful socket check and a Send receipt can arrive in either order. Hold a ready result until
    /// focused Sends have settled, so replay takes the accepted input mark even if the form is already gone.
    pub(crate) fn answer_handoff(waiter: &Entity<Self>, mark: Mark, cx: &App) -> Handoff {
        let pending = &waiter.read(cx).pending_sends;
        pending.set(pending.get() + 1);
        let waiter = waiter.downgrade();
        Box::new(move |accepted, cx| {
            let _ = waiter.update(cx, |waiting, cx| {
                waiting.pending_sends.set(waiting.pending_sends.get() - 1);
                if accepted && !crate::focus::has_moved_on(&mark, cx) {
                    waiting.mark = mark;
                }
                waiting.changed(cx);
            });
        })
    }

    fn release(&self, cx: &mut App) {
        if self.active() {
            self.operations
                .update(cx, |operations, cx| operations.release(&self.key, cx));
        }
    }

    fn restart_deadline(&mut self, cx: &mut Context<Self>) {
        let weak = cx.weak_entity();
        self.deadline = Some(ticker::after(ABANDON_AFTER, cx, move |cx| {
            let _ = weak.update(cx, |waiting, cx| {
                waiting.finish(
                    Err(HostText::from_host("SSH sign-in timed out. Try again.")),
                    cx,
                );
            });
        }));
    }

    /// The deadline and host hold belong to the wait, even when there's no result to pass on.
    /// Taking the continuation also makes later observations and the release hook inert.
    fn take_completion(&mut self, cx: &mut App) -> Option<Completion> {
        self.release(cx);
        self.deadline = None;
        self.complete.take()
    }

    fn finish(&mut self, result: Result<(), HostText>, cx: &mut Context<Self>) {
        if let Some(complete) = self.take_completion(cx) {
            let mark = self.mark;
            cx.defer(move |cx| complete(result, mark, cx));
        }
    }

    /// A stream change can arrive before the pending command reply. Read the current collection on the first
    /// observation too, keeping the result authoritative even when the question has already disappeared.
    fn changed(&mut self, cx: &mut Context<Self>) {
        if !self.active() {
            return;
        }
        if session::current_operations(cx).as_ref() != Some(&self.operations) {
            self.finish(
                Err(HostText::from_host(
                    "The connection closed during SSH sign-in.",
                )),
                cx,
            );
            return;
        }
        if !self.ready {
            let Some(store) = session::current_store(cx) else {
                return;
            };
            let collections = store.read(cx).collections();
            if let Some(completion) = collections.get::<SshSignInCompletion>(&self.attempt) {
                match &completion.outcome {
                    SshSignInOutcome::Ready => {
                        self.ready = true;
                        self.deadline = None;
                    }
                    SshSignInOutcome::Cancelled { .. } if matches!(self.caller, Caller::Plan) => {
                        // Only the helm can tell that Cancel stopped a registered host's planning
                        // check without connecting. There's nothing to replay or report (R-1AZV3).
                        drop(self.take_completion(cx));
                        return;
                    }
                    SshSignInOutcome::Cancelled { reason }
                    | SshSignInOutcome::Failed { reason } => {
                        self.finish(Err(HostText::from_host(reason.as_str())), cx);
                        return;
                    }
                }
            } else if let Some(question) = collections
                .ordered::<SshQuestion>()
                .into_iter()
                .find(|question| question.attempt == self.attempt)
                && self.question.as_deref() != Some(&question.id)
            {
                self.question = Some(question.id.clone());
                self.restart_deadline(cx);
            }
        }
        // A refused Remove or Forget can leave a valid Ready to replay. The operation store notifies when the reply frees
        // the key. The replay still names the original host if it was removed first.
        let removing = matches!(
            self.operations.read(cx).in_flight(&self.key),
            Some(Work::RemoveHost | Work::ForgetHost)
        );
        if self.ready && self.pending_sends.get() == 0 && !removing {
            self.finish(Ok(()), cx);
        }
    }
}

/// Run a registered host's planning command normally until it returns a pending sign-in. After the setup
/// connection answers, send the same command through its ordinary planning path. Consumers handle the normal
/// refusal and success replies in their own terms, including whether a further confirmation is required.
/// A confirmed cancellation during sign-in drops `settled` even for Update and setup without asking.
/// Those still need a plan before they can start. A run already accepted reports through host progress.
///
/// `first_answer` runs once, when the helm has answered the first request: with a plan, a refusal or a sign-in
/// question. By then the helm has given back the planning slot the request used (R-WWEPC), so Update all sends its next
/// host then. The exception is the helm's own timeout reply: the check behind it goes on and keeps its slot, which the
/// app cannot see. It runs after `settled`, so a confirming request `settled` sends is on the channel before anything
/// `first_answer` sends. It never runs for the replay after a sign-in, for a command that was not sent (an `Err`), or
/// after a reset.
pub(super) fn plan(
    key: OpKey,
    command: Command,
    mark: Mark,
    window: AnyWindowHandle,
    cx: &mut App,
    first_answer: Option<FirstAnswer>,
    settled: impl FnOnce(Result<&Settled, HostText>, Mark, &mut App) + 'static,
) -> Result<(), NotStarted> {
    let operations = session::current_operations(cx).ok_or(NotStarted::Retired)?;
    let replay = command.clone();
    let planned = key.clone();
    operations.update(cx, |operations, cx| {
        operations.start(&key, command, cx, move |result, cx| {
            let Some(pending) = pending(&result.outcome) else {
                settled(Ok(result), mark, cx);
                if let Some(first_answer) = first_answer {
                    first_answer(cx);
                }
                return;
            };
            let attempt = pending.attempt;
            let waiting = Waiting::start(
                Caller::Plan,
                attempt.clone(),
                planned.clone(),
                replay.work(),
                mark,
                move |result, mark, cx| match result {
                    Ok(()) => {
                        let _ = plan(planned, replay, mark, window, cx, None, settled);
                    }
                    Err(reason) => settled(Err(reason), mark, cx),
                },
                cx,
            );
            if let Some(waiting) = waiting {
                let _ = window.update(cx, |_, window, cx| {
                    crate::sign_in::watch_setup(attempt, waiting, window, cx);
                });
            }
            if let Some(first_answer) = first_answer {
                first_answer(cx);
            }
        })
    })
}

/// A confirmed run can start another setup master if the one used to plan has expired. For a new SSH host
/// the same action also allows the new host's sessions sign-in after the Add dialog closes.
pub(super) fn accepted(
    outcome: &Outcome,
    adding_ssh_host: bool,
    mark: Mark,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    let Outcome::Accepted(Some(body)) = outcome else {
        return;
    };
    let Ok(run) = <RunAccepted as serde::Deserialize>::deserialize(body) else {
        return;
    };
    let _ = window.update(cx, |_, window, cx| {
        crate::sign_in::started_run(run.host_id, run.run_id, adding_ssh_host, mark, window, cx);
    });
}
