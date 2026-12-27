//! The Delete of a session in a disposable environment (a Tensorlake sandbox or a Podman container Farhelm made for
//! it): which of its two Deletes a click asks, what each question says and sends, and how the helm's answer settles.
//!
//! R-CNY1E: only the Farhelm inside the environment knows which sessions it holds, so no Delete decides from this
//! window's list that a session is the last. Ported from the old app at the reference commit `24bc0580`:
//! `sandbox_sessions.rs` (`DeleteScope`, `delete_scope`), `api/sandbox_sessions.rs` (`delete_in_environment` and its
//! reply classes), the row's and the header's environment Delete questions in `list/row.rs` and `session_view.rs`, and
//! `list/view.rs` (`admit_delete`, `unasked_follow_up`, `delete_kept_text`). The words are the provider's
//! ([`crate::environment_ui::ProviderUi`]); nothing here names a provider. Here's the TLDR of the rules:
//!
//! - **Two lanes** ([`Lane`]). The session lane asks the environment's own Farhelm to delete this session and, if no
//!   other session remains, to seal the environment, which the helm then destroys
//!   (`?delete_environment_session=true`); its question states both outcomes and is answered **Delete session**. The
//!   whole lane destroys the environment with everything in it, listed or not (`?delete_sandbox=true`), behind the
//!   warning that says so, answered **Delete session and sandbox** or **Delete session and container**. It is offered
//!   only when the helm cannot ask.
//! - **The lane is chosen at the click, from the hosts read** ([`lane`]): the whole lane only when a successful read
//!   lists the host as not connected (suspended, paused, unreachable, a version this helm cannot talk to). A failed
//!   read, which keeps the hosts it last listed, picks the session lane, so an uncertain read never widens the consent
//!   the user is asked for: the helm decides again when it sends, and answers "unasked" when it cannot ask. Never by
//!   the provider, and never by the suspended state as such. Before the first hosts read a session is not known to be
//!   an environment session at all (`super::environment::Environment::of` needs its host listed), so it gets the
//!   ordinary Delete, which the helm refuses for such a session; the old app also knew one only by its listed host
//!   (its `owned_host`).
//! - **The answer sends the lane it was asked in.** The lane is frozen into the question with everything else it
//!   shows ([`Asked`], inside `super::delete::Frozen`). A reconnect replaces an open whole-environment offer with
//!   a session question requiring a fresh answer. A session Delete answered after the host disconnected meets
//!   "unasked" (next rule); the reverse, a whole-lane answer becoming a session Delete, cannot happen, and neither can
//!   the whole lane without its own answer.
//! - **Always asked.** Neither question is ever skipped, whatever Skip session confirmations says and even for a
//!   session with nothing alive (R-KZ5JW: an environment session's Delete is never skipped). Each states its lane's
//!   consequence, then on one line the environment's own name and the session's quoted title (`Sandbox <name>, session
//!   "<title>"`), and no managed-checkout line, since an environment's checkouts go with it or are discarded. The
//!   consequence holds no host value, so that the prompt always shows it whole ([`super::delete::question`]). The row
//!   menu's and the header's Delete help name the lane a click would ask in ([`help`]).
//! - **Sending.** One request on the session's own key, as [`Work::EnvironmentDelete`], so the row and the header show
//!   it as a Delete in flight and the session's other commands wait. Both warnings cover all tabs. A session Delete
//!   still requires the displayed failed run (R-5939G). An answer given once the environment started being deleted
//!   sends nothing, as the old answer was disabled then.
//! - **Settling** ([`settle`]). A success records removal (`super::delete::record_removal`) and
//!   puts the result in the Delete notice band: a session-lane reply with a count says the environment stays and how
//!   many other sessions its Farhelm counted, and every other success retires an earlier count for the same host
//!   ([`super::delete_notice`]). A 404 counts as deleted: an earlier Delete, perhaps elsewhere, sealed and destroyed
//!   the environment. On a 504 the session lane keeps a neutral notice (R-1CJK0). The whole lane leaves the
//!   explanation to the host's pushed state (R-P529B). Automatic selection skips the session from then on,
//!   until another Delete of it gets an answer (`super::delete::timed_out`). A session-lane answer carrying the helm's
//!   "unasked" marker (the helm could not confirm the outcome) asks the whole-lane question where the first one was
//!   asked, the row's menu button or the header's Delete, when the user has not moved on since answering (the operation
//!   store's [`Settled::user_moved_on`]), and only the helm's own marker does that, never its words. The refusal
//!   stays on the session like other Delete failures, even when the question opens.
//! - **No trash cue.** An environment Delete never archives a checkout, so it never plays the archive cue, and the
//!   whole lane's reply carries no notice to show (R-0KDNY: whole-sandbox deletion "shows no archive cue or
//!   not-archived notice").
//!
//! See R-1CJK0 for a late session Delete and R-3575J for a late failure in the whole lane. While the environment stays
//! connected but its Farhelm does not answer, Hosts' Delete sandbox is the way out.
//!
//! NOTE: An "unasked" answer that arrives after the user moved on opens nothing: the helm's words stay on the row, as a
//! refusal does, and the next click picks its lane from the hosts read again. Nothing remembers the answer, so if the
//! host still reads connected then (a read that lags the helm's own view), that click asks in the session lane once
//! more and meets "unasked" again. The old app's question could wait on a closed menu; a GPUI question cannot open
//! behind the user's back.
//!
//! The bulk Delete of marked sessions (`super::bulk`) sends these same two Deletes, frozen with its own question,
//! through [`start`]: one session-lane Delete per marked session of a connected environment, and one whole-lane Delete
//! per environment the helm cannot ask. It settles each the same way but never asks again: an "unasked" answer leaves
//! the helm's words on the row, as the old bulk Delete did.

use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Collections, Method, PathError};
use farhelm_proto::FailedRun;
use farhelm_proto::ui_channel::{HostStateView, HostView, SessionRow};
use gpui::App;

use super::bulk::BulkStatement;
use super::delete::{self, Frozen};
use super::delete_notice;
use super::environment::{self, CARRIES_ON, Environment};
use super::status::HostLookup;
use crate::components::{HoverHelp, Tier};
use crate::environment_ui::ProviderUi;
use crate::focus::Mark;
use crate::host_text::HostSentence;
use crate::operations::{Command, HelmMarker, NotStarted, OpKey, Outcome, Settled, Work};
use crate::prompt::Answer;
use crate::session;

/// The status the helm answers a Delete of a session it does not know: counted as deleted (the module docs).
const GONE: u16 = 404;

/// Which of an environment session's two Deletes a question asks for (the module docs' first rule): the old
/// `DeleteScope`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lane {
    /// Ask the environment's own Farhelm to delete this session, and to seal the environment if it was the last.
    Session,
    /// Destroy the whole environment with everything in it, behind the warned question.
    Whole,
}

/// What an environment session's Delete question froze besides the session's key: its environment's host and provider,
/// the lane, and the environment's own name as the question showed it. The host and the provider travel with the
/// answer, so its result is worded for the right resource and tagged with the right host even after the registry
/// changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Asked {
    pub(crate) host: i64,
    pub(crate) ui: ProviderUi,
    pub(crate) lane: Lane,
    /// An explicit refusal from the helm can outrun the registry. Only that connection
    /// may still look connected while the whole-environment offer is valid.
    pub(super) unasked_on: Option<u64>,
    /// The environment's name, raw host text; empty when the helm has none, and then the question names no resource.
    pub(crate) name: String,
}

/// How a Delete asked somewhere asks the whole-lane question there again once the helm answers "unasked": handed the
/// frozen question to ask and the mark the prompt opens under, it says whether the question opened. The row's and the
/// header's ask their own way (`super::delete`'s `SessionList::delete`, `session_pane/header.rs`), so each hands its own
/// to the answer it confirms with ([`super::delete::confirming`]).
pub(crate) type AskAgain = Rc<dyn Fn(Frozen, Mark, &mut App) -> bool>;

// ---- Which lane, and what the questions say ---------------------------------------------------------------------

/// The lane a click on a session whose environment is `host` asks in (the module docs' second rule): the whole lane only
/// when a successful hosts read lists the host in a state other than connected. The pending and absent arms are
/// unreachable from production today, since [`asked`] knows an environment session only by its listed host; they pick
/// the session lane anyway, so that a caller that reaches them can never widen the consent.
pub(super) fn lane(collections: &Collections, host: i64) -> Lane {
    match HostLookup::of(collections, host) {
        HostLookup::Known(host) if !matches!(host.state, HostStateView::Connected { .. }) => {
            Lane::Whole
        }
        HostLookup::Known(_) | HostLookup::Pending | HostLookup::Failed | HostLookup::Absent => {
            Lane::Session
        }
    }
}

/// What a Delete of `row` would freeze now, or `None` for a session that is not an environment session (an ordinary
/// host, or a host the registry does not list), read from the current UI session's store.
pub(crate) fn asked(row: &SessionRow, cx: &App) -> Option<Asked> {
    asked_in(row, session::current_store(cx)?.read(cx).collections())
}

/// [`asked`] from `collections`, the store's as the caller already holds them: the bulk Delete freezes each marked
/// session's lane this way, from the hosts read that supplied the drawn bar (`super::bulk`).
pub(super) fn asked_in(row: &SessionRow, collections: &Collections) -> Option<Asked> {
    let environment = Environment::of(row, collections)?;
    Some(Asked {
        host: environment.host.id,
        ui: environment.ui,
        lane: lane(collections, environment.host.id),
        unasked_on: None,
        name: environment.name().to_owned(),
    })
}

/// The row menu's and the header's Delete help for a session in `environment`, while a click would ask in the lane
/// [`lane`] picks from `collections` now: what the question will offer.
pub(crate) fn help(environment: Environment, collections: &Collections) -> &'static str {
    match lane(collections, environment.host.id) {
        Lane::Session => environment.ui.session_delete_help(),
        Lane::Whole => environment.ui.whole_delete_help(),
    }
}

impl Asked {
    /// A failed hosts read is no evidence of recovery. Compare connection tokens
    /// because a reconnect can arrive without an intervening disconnected frame.
    fn connected(&self, collections: &Collections) -> Option<u64> {
        match HostLookup::of(collections, self.host) {
            HostLookup::Known(host) if matches!(host.state, HostStateView::Connected { .. }) => {
                Some(host.incarnation)
            }
            _ => None,
        }
    }

    /// Consent can narrow only by asking again. A later disconnect never widens it.
    pub(super) fn reconnected(&self, collections: &Collections) -> bool {
        self.lane == Lane::Whole
            && self
                .connected(collections)
                .is_some_and(|id| Some(id) != self.unasked_on)
    }

    /// The question's answer: the lane's label and help, in the danger tier.
    pub(super) fn answer(&self) -> Answer {
        let (label, help) = match self.lane {
            Lane::Session => (
                self.ui.session_delete_label(),
                self.ui.session_delete_help(),
            ),
            Lane::Whole => (self.ui.whole_delete_label(), self.ui.whole_delete_help()),
        };
        Answer::new(label, HoverHelp::tooltip(help), Tier::Danger)
    }

    /// The single-session question states the risk before naming the environment and session.
    pub(super) fn lane_consequence(&self) -> String {
        match self.lane {
            Lane::Session => self.ui.session_delete_consequence(),
            Lane::Whole => self.ui.whole_delete_warning().to_owned(),
        }
    }

    /// Only the first row sharing a whole-environment Delete shows this full warning. Later rows
    /// say they go with it (see `super::bulk`'s `consequences`).
    pub(super) fn bulk_lane_consequence(&self) -> BulkStatement {
        match self.lane {
            Lane::Session => BulkStatement::new(self.ui.bulk_session_delete_consequence()),
            Lane::Whole => BulkStatement::new(self.ui.whole_delete_warning()),
        }
    }

    /// `line`, the question's still empty line for host values, begun with the environment's own name when the helm gave
    /// one. The session's quoted title follows it.
    pub(super) fn named(&self, line: HostSentence) -> HostSentence {
        if self.name.is_empty() {
            line
        } else {
            self.ui.resource_label(line, &self.name)
        }
    }
}

// ---- Sending and settling ---------------------------------------------------------------------------------------

/// A connected session Delete can only stop the failed run the row showed. A separate whole-environment
/// confirmation authorizes destroying even unlisted sessions and makes no promise about any single run.
pub(crate) fn command(
    session: &str,
    lane: Lane,
    failed_run: Option<FailedRun>,
) -> Result<Command, PathError> {
    let (flag, run) = match lane {
        Lane::Session => ("delete_environment_session", failed_run),
        Lane::Whole => ("delete_sandbox", None),
    };
    let path = ApiPath::api(&["sessions", session])?.with_query(&[(flag, "true")])?;
    Ok(Command::new(
        Work::EnvironmentDelete,
        Method::Delete,
        delete::with_failed_run(path, run)?,
        None,
        format!("DELETE /api/sessions/[session]?{flag}=true"),
    ))
}

/// Send the environment Delete `frozen` holds through the operation store, on its session's key, and settle it
/// ([`settle`]) with `again` as the way to ask the whole lane if the helm answers "unasked". Nothing is sent for a
/// session with a request in flight or whose environment is being deleted now, and its row says which.
pub(super) fn send(frozen: Frozen, again: Option<AskAgain>, cx: &mut App) {
    if frozen.environment.is_none() {
        return;
    }
    let key = frozen.key.clone();
    if environment::deleting_reason(&key, cx).is_some() {
        super::bulk::not_started(&key, Work::EnvironmentDelete, "Delete", cx);
        return;
    }
    if let Err(refused) = start(frozen, again, |_, _| {}, cx) {
        super::bulk::not_sent(&key, Work::EnvironmentDelete, "Delete", refused, cx);
    }
}

/// [`send`] for a caller that has to know what happened, the bulk Delete (`super::bulk`): send `frozen`'s environment
/// Delete in the lane it froze, with no check of the environment's phase (the bulk Delete's admission refuses a session
/// being deleted through `super::menu::refused`), and say why nothing was sent. A `frozen` with no environment Delete
/// sends nothing and reads as [`NotStarted::Retired`], the refusal that shows nothing on a row; no caller passes one.
/// Once it has settled ([`settle`]), `then` runs, told whether the helm answered the 504 that says the Delete carries on
/// past its bound: the bulk Delete sends nothing more into that environment then. A reset drops `then` with the
/// Delete's own waiting.
pub(super) fn start(
    frozen: Frozen,
    again: Option<AskAgain>,
    then: impl FnOnce(bool, &mut App) + 'static,
    cx: &mut App,
) -> Result<(), NotStarted> {
    let Some(mut asked) = frozen.environment.clone() else {
        tracing::warn!("an environment Delete without its environment was not sent");
        return Err(NotStarted::Retired);
    };
    // Bind a possible follow-up offer to the connection at dispatch. A newer
    // connection may already have arrived by the time the reply comes back.
    if again.is_some() && asked.lane == Lane::Session {
        // Keep the last known token across a failed read. Recovering the
        // registry alone does not mean the host has reconnected.
        asked.unasked_on = session::current_store(cx).and_then(|store| {
            store
                .read(cx)
                .collections()
                .get::<HostView>(&HostView::key(asked.host))
                .map(|host| host.incarnation)
        });
    }
    super::start_request(
        &OpKey::session(&frozen.key),
        command(&frozen.key, asked.lane, frozen.guard.failed_run()),
        cx,
        move |settled, cx| {
            let carries_on = settle(frozen, asked, again, settled, cx);
            then(carries_on, cx);
        },
    )
    .inspect_err(|refused| {
        if let NotStarted::Path(_) = refused {
            tracing::warn!("a session key that cannot be a path segment was not deleted");
        }
    })
}

/// Return whether the Delete carries on, so a batch can stop sending to this host. A batch supplies
/// no `again`, so an "unasked" refusal stays on the row without opening another question.
fn settle(
    frozen: Frozen,
    asked: Asked,
    again: Option<AskAgain>,
    settled: &Settled,
    cx: &mut App,
) -> bool {
    delete::record_answer(&frozen.key, &settled.outcome, cx);
    let refusal = match &settled.outcome {
        Outcome::Done(reply) => {
            delete::record_removal(&frozen.key, cx);
            // Only the session lane's reply says anything: the whole lane's carries no count and no checkout notice.
            let (kept, notice, notice_id) = match asked.lane {
                Lane::Session => {
                    let outcome = delete::decode(reply.as_ref()).unwrap_or_default();
                    (
                        outcome
                            .environment_remaining
                            .map(|remaining| asked.ui.delete_kept(remaining)),
                        outcome.notice,
                        outcome.notice_id,
                    )
                }
                Lane::Whole => (None, None, None),
            };
            delete_notice::publish_environment(asked.host, kept, notice, notice_id, cx);
            return false;
        }
        // These routes never accept long work (202); nothing is shown if one ever does.
        Outcome::Accepted(_) => return false,
        Outcome::Refused(refusal) => refusal,
    };
    if refusal.status == CARRIES_ON {
        // The push that would clear the notice can beat the reply. The list observes operations
        // and would retire it too. Check here to avoid recording an already obsolete notice.
        let show = asked.lane == Lane::Session
            && !session::current_store(cx).is_some_and(|store| {
                environment::delete_settled(store.read(cx).collections(), &frozen.key, asked.host)
            });
        if let Some(operations) = session::current_operations(cx) {
            let key = OpKey::session(&frozen.key);
            operations.update(cx, |operations, cx| {
                if show {
                    operations.notice(
                        &key,
                        Work::EnvironmentDelete,
                        asked.host,
                        refusal.words.clone(),
                        cx,
                    );
                } else {
                    operations.forget(&key, cx);
                }
            });
        }
        return true;
    }
    if refusal.status == GONE {
        delete::record_removal(&frozen.key, cx);
        delete_notice::publish_environment(asked.host, None, None, None, cx);
        if let Some(operations) = session::current_operations(cx) {
            operations.update(cx, |operations, cx| {
                operations.forget(&OpKey::session(&frozen.key), cx)
            });
        }
    } else if asked.lane == Lane::Session
        && refusal.has(HelmMarker::EnvironmentUnasked)
        && !settled.user_moved_on
        && let Some(again) = again
    {
        // Opening the question doesn't mean the user saw the warning. A reconnect can
        // replace it before the first frame, so keep the refusal on the session.
        let whole = Frozen {
            environment: Some(Asked {
                lane: Lane::Whole,
                ..asked
            }),
            ..frozen
        };
        again(whole, Mark::take(cx), cx);
    }
    false
}
