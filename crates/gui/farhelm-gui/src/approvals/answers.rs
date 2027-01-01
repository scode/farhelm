//! Answering an approval card: the command, the answer bar's pause, and a late answer's notice.
//!
//! The answers pause whenever what they answer changes, or they move on screen (R-6DGH0, [`Arming`]), so that a click
//! already on its way cannot give an answer the user didn't aim at. The first answer pressed wins, an answer that
//! arrives after its request stopped waiting says so (R-FBNMB), and if turning the setting on fails, nothing is
//! approved and the card stays up with the reason (R-J5RH7). Ported from the old app's `ApprovalCards` answer
//! handling at the reference commit, which knew only the first kind of change.
//!
//! An answer is work in the operation store under the request's own key ([`OpKey::approval`]), so the first answer
//! pressed holds the key and a second one is refused until the first settles, a refusal stays on the request's key for
//! the card to show (an Always allow whose setting could not be stored), and a reset drops the wait. The helm pushes a
//! request's removal before it replies to the answer that removed it, so a card that answered never needs hiding by
//! hand: the store already lacks it.
//!
//! A late answer is the helm's 410: the request had already stopped waiting (answered elsewhere, expired, its session
//! deleted or its connection gone), and the helm gives that its own status precisely so a client cannot mistake it for
//! a refusal it must show, as the old app's `AnswerOutcome::Gone` did. Any other refusal stays on the request's key,
//! even when the request goes at about the same time: an Always allow refused for a changed install wrote no setting,
//! and calling it late would wrongly say the setting may have been turned on.
//!
//! The answer route waits on no host, so it needs no bound of its own (R-JC44E): it reads the
//! helm's memory and database, briefly takes the host's cache-write lock for an Always allow, and for a host add's
//! Allow waits on the add handler's in-memory receipt, which a dropped handler turns into a prompt 410.

use std::time::Duration;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::approvals::{ApprovalAnswer, ApprovalAnswerRequest, StopFacts, StopGuard};
use gpui::{App, Context, Entity, WeakEntity};

use crate::host_text::HostSentence;
use crate::notices::{self, Notice};
use crate::operations::{Command, NotStarted, OpKey, Outcome, Settled, Work};
use crate::ticker::{self, Deadline};

/// How long the answer buttons stay disarmed after the waiting list or the expanded request changes, or after they
/// moved: long enough to absorb a double click's second click and a click already on its way, short enough not to be
/// noticed when nothing moved (the old app's `ARM_DELAY_MS`).
pub const ARM_DELAY: Duration = Duration::from_millis(700);

/// What can change under a lifecycle card without a new request. For Replace keep only the
/// session key and the presence of a warning. The unsent text stays in the editor.
#[derive(PartialEq)]
pub(super) enum LifecycleReading {
    Stop(StopFacts),
    Replace { key: String, warned: bool },
}

/// The answer bar's pause (R-4VRJV). A change to the list, the expanded request or its live facts
/// ([`Arming::observe_card`]) disarms the bar, as does drawing it somewhere else ([`Arming::moved`]).
/// Each pause replaces the previous deadline, so an older pause can never arm a newer card.
///
/// It is the region's own state, not a copy of the store: what it remembers is what the region last showed, which is
/// only ever compared with what it shows now.
#[derive(Default)]
pub struct Arming {
    shown: Option<(Vec<String>, Option<String>)>,
    lifecycle: Option<LifecycleReading>,
    custom_agent_name: Option<String>,
    requesting_host: Option<HostSentence>,
    /// A click can span a pause, even two changes that cancel each other out. Its handler must belong
    /// to the latest pause even when the request id and the facts are back to their old values.
    revision: u64,
    armed: bool,
    deadline: Option<Deadline>,
}

/// [`Arming::default`] is disarmed with nothing shown yet, so the first requests the region shows start their pause.
impl Arming {
    /// Whether answers may be sent now.
    pub fn armed(&self) -> bool {
        self.armed
    }

    /// Which pause the current buttons belong to. This stays fixed when that pause expires.
    pub(super) fn revision(&self) -> u64 {
        self.revision
    }

    /// An answer bar already armed, for a screenshot scene, which cannot let the pause run out.
    #[cfg(test)]
    pub fn armed_for_scene() -> Self {
        Arming {
            armed: true,
            ..Arming::default()
        }
    }

    /// Fixtures that exercise only list and selection changes have no live facts.
    #[cfg(test)]
    pub fn observe(
        &mut self,
        waiting: Vec<String>,
        expanded: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.observe_card(waiting, expanded, None, None, None, cx);
    }

    /// Pause on a change to the waiting IDs in order, the expanded ID, or the expanded card's Stop reading,
    /// Replace warning or displayed custom agent or host name. Any can change while the bar stays put (R-4VRJV).
    /// An empty list only disarms the buttons.
    ///
    /// Call it from the update that changed what is shown (a store change, a header chosen), never while drawing: a
    /// notify requested while drawing is dropped.
    pub(super) fn observe_card(
        &mut self,
        waiting: Vec<String>,
        expanded: Option<String>,
        lifecycle: Option<LifecycleReading>,
        custom_agent_name: Option<String>,
        requesting_host: Option<HostSentence>,
        cx: &mut Context<Self>,
    ) {
        let shown = (waiting, expanded);
        if self.shown.as_ref() == Some(&shown)
            && self.lifecycle == lifecycle
            && self.custom_agent_name == custom_agent_name
            && self.requesting_host == requesting_host
        {
            return;
        }
        let empty = shown.0.is_empty();
        self.shown = Some(shown);
        self.lifecycle = lifecycle;
        self.custom_agent_name = custom_agent_name;
        self.requesting_host = requesting_host;
        if empty {
            // Nothing is shown, so nothing can be pressed: no pause runs and nothing redraws, so a window with no
            // request waiting sees no frame from the answer bar. The next request to show starts its pause, being a
            // change from this.
            self.armed = false;
            self.deadline = None;
            return;
        }
        self.pause(cx);
    }

    /// Draft edits arrive independently of the store. Typing another character while the warning
    /// is already up leaves the answers alone, and needn't copy the waiting list on every keystroke.
    pub(super) fn observe_drafts(&mut self, cx: &mut Context<Self>) {
        if let Some(LifecycleReading::Replace { key, warned }) = &mut self.lifecycle {
            let loss = crate::drafts::replacement_loss(key, cx);
            if *warned != loss {
                *warned = loss;
                self.pause(cx);
            }
        }
    }

    /// Draw the same reading that started the pause.
    pub(super) fn warns_about_draft(&self) -> bool {
        matches!(
            self.lifecycle,
            Some(LifecycleReading::Replace { warned: true, .. })
        )
    }

    /// The answer bar of the request `id` was drawn at another place or size than before: a new pause, as for a change
    /// of what is shown. Ignored unless `id` is the expanded request, since the call comes after the frame that drew the
    /// bar and the card may have changed since, which started a pause of its own.
    ///
    /// Like [`Arming::observe_card`], never call it while drawing.
    pub fn moved(&mut self, id: &str, cx: &mut Context<Self>) {
        let expanded = self.shown.as_ref().and_then(|(_, id)| id.as_deref());
        if expanded == Some(id) {
            self.pause(cx);
        }
    }

    /// Disarm the answers and arm them [`ARM_DELAY`] from now, in place of any pause already running.
    fn pause(&mut self, cx: &mut Context<Self>) {
        self.revision += 1;
        self.armed = false;
        let arming: WeakEntity<Arming> = cx.weak_entity();
        self.deadline = Some(ticker::after(ARM_DELAY, cx, move |cx| {
            arming
                .update(cx, |arming, cx| {
                    arming.armed = true;
                    cx.notify();
                })
                .ok();
        }));
        cx.notify();
    }
}

/// Keep the answer and its guard together in one POST. Retrying without the guard
/// would change what the user approved (R-98CDX).
pub fn command(id: &str, body: ApprovalAnswerRequest) -> Result<Command, PathError> {
    Ok(Command::new(
        Work::Answer,
        Method::Post,
        ApiPath::api(&["approvals", id])?,
        serde_json::to_value(body).ok(),
        "POST /api/approvals/[request]",
    ))
}

/// Whether a press sent its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// The answer is on its way.
    Sent,
    /// The answer bar was paused when the press arrived, so nothing was sent.
    Paused,
}

/// Send `answer` to the request `id` unless the answer bar is paused, and handle its outcome: the helm's 410 posts the
/// late-answer notice, in its Always-allow form after an Always allow (whose host setting the helm stores before it
/// looks for the request); any other refusal stays on the request's key for the card to show
/// ([`crate::operations::Operations::failure`]). Pass the Stop facts from the presented card. Looking up the
/// latest count here could drop a guard the user relied on (R-1K60C).
///
/// Checks the pause when the press arrives, not only when the buttons were drawn: a click already on its way when the
/// list changed must not reach the next request. Refuses with [`NotStarted::Busy`] when an answer to this request is
/// already in flight: the first answer pressed wins.
pub fn send(
    id: &str,
    answer: ApprovalAnswer,
    stop: Option<&StopFacts>,
    arming: &Entity<Arming>,
    cx: &mut App,
) -> Result<Sent, NotStarted> {
    let always = matches!(
        answer,
        ApprovalAnswer::AlwaysAllow | ApprovalAnswer::AlwaysAllowOwnHost
    );
    let stop_guard = match answer {
        ApprovalAnswer::Allow
        | ApprovalAnswer::AlwaysAllow
        | ApprovalAnswer::AlwaysAllowOwnHost => {
            (stop.and_then(|facts| facts.open_tabs) == Some(0)).then_some(StopGuard::NoOpenTabs)
        }
        ApprovalAnswer::Deny | ApprovalAnswer::TunnelAndOpen => None,
    };
    let body = ApprovalAnswerRequest {
        answer,
        host_add: None,
        stop_guard,
    };
    start(id, body, arming, cx, move |settled, cx| {
        settle(always, settled, cx);
    })
}

/// Send `body` to the request `id` unless the answer bar is paused, under the request's own key, and hand its reply
/// to `on_settled` alone: what [`send`] does for a card, without the late notice. The Add host dialog answers an agent's
/// host add through it and decides itself what each reply shows ([`super::host_add`]). Refuses with
/// [`NotStarted::Busy`] while an answer to the request is in flight, whichever surface sent it.
pub fn start(
    id: &str,
    body: ApprovalAnswerRequest,
    arming: &Entity<Arming>,
    cx: &mut App,
    on_settled: impl FnOnce(&Settled, &mut App) + 'static,
) -> Result<Sent, NotStarted> {
    if !arming.read(cx).armed() {
        return Ok(Sent::Paused);
    }
    start_unpaused(id, body, cx, on_settled)?;
    Ok(Sent::Sent)
}

/// [`start`] without the answer bar's pause, for an answer whose press already passed it and that went on through a
/// question since: Tunnel and open's tunnel warning, whose Allow answers the card the user pressed, not one that moved
/// under the pointer ([`super::tunnel`]).
pub fn start_unpaused(
    id: &str,
    body: ApprovalAnswerRequest,
    cx: &mut App,
    on_settled: impl FnOnce(&Settled, &mut App) + 'static,
) -> Result<(), NotStarted> {
    let command = command(id, body).map_err(NotStarted::Path)?;
    let Some(operations) = crate::session::current_operations(cx) else {
        return Err(NotStarted::Retired);
    };
    operations.update(cx, |operations, cx| {
        operations.start(&OpKey::approval(id), command, cx, on_settled)
    })
}

/// What an answer's reply means once it arrives: only the helm's 410 is a late answer. Shared with Tunnel and open,
/// whose answer goes out once the tunnel warning is answered ([`super::tunnel`]).
pub(super) fn settle(always: bool, settled: &Settled, cx: &mut App) {
    let Outcome::Refused(refusal) = &settled.outcome else {
        return;
    };
    if refusal.status != GONE {
        return;
    }
    post_late(always, cx);
}

/// Post the late-answer notice, in its Always-allow form after an Always allow, replacing the other form if it shows.
/// The Add host dialog posts it too when its own Allow was late, since it closes then and the notice is where the user
/// learns that nothing was added ([`crate::hosts::add`]).
pub(crate) fn post_late(always: bool, cx: &mut App) {
    notices::withdraw(Notice::LateAnswer { always: !always }, cx);
    notices::post(Notice::LateAnswer { always }, cx);
}

/// The helm's status for an answer to a request that no longer waits.
pub(super) const GONE: u16 = 410;
