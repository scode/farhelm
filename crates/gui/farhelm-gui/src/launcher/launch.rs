//! Launching: what happens to a New, Clone, Replace with or Restart with from the press of Launch on a complete draft
//! until its reply has been dealt with, and to a quick launch prepared out of sight before it is started or shown.
//!
//! `CONTRACT/launcher-flow.md` and `CONTRACT/keyboard-focus.md`. Ported
//! from the old app's submit path in `list/create_form.rs` and the reply handling in `list/view.rs` at reference commit
//! `24bc0580`, without its intent keys, request fences and return admission: the ordered channel and the operation
//! store replaced them. Here's the TLDR:
//!
//! - **One submit path.** [`start`] sends the draft's [`Request`] through the operation store and hides the launcher:
//!   a create under a fresh launch key and [`Work::Launch`], or a Replace with or Restart with under its source's own
//!   key with [`Work::Replace`] or [`Work::Restart`], the plain operation's route, key and work, so the source's row
//!   and header treat both alike. One
//!   intended launch yields one session or a clear error: the launcher is not drawn while the request is out, so nothing
//!   can press Launch again or edit the draft it sent.
//! - **Inspect before resuming autonomous work.** The inspection occupies the same slot and source key. An
//!   active or unknown goal brings the draft back with a question. Only the final dispatch can start a session.
//! - **Hidden, not closed.** The launcher's dialog layer closes, which gives the page back to the user (R-CQBAQ: "its
//!   hidden launcher releases that isolation"), but the launcher itself stays here in the slot, with its draft and
//!   fields. There is one slot per UI session, so a reset drops whatever it keeps, the drafts included (decided by the
//!   maintainer for the migration: drafts do not survive a reset).
//! - **Initial prompt.** An accepted session's recovery copy lives with the desktop drafts, keyed by
//!   session ID. If we can't identify the session, the launch slot keeps the copy for New instead.
//!   [`exit_loss`] counts those copies and the edited first messages still in launcher forms.
//! - **Success** opens the new session and clears any filters that hide it. If the user moved on, the "Started"
//!   report explains when a filter hides the row instead ([`opened`]). A Replace with's success is plain Replace's.
//!   Its replacement opens only while its source is still the open session.
//! - **A refusal** brings the same launcher back with its draft and the reason beside the action if the user has
//!   not moved on. Otherwise a notice offers it ([`LaunchNotice::NotStarted`]) and the launcher
//!   joins the slot's waiting forms ([`Returned`]) until the user opens that notice or asks for the same action on the
//!   same session again (R-G2CDR). It no longer keeps the launcher busy, so other launches go ahead beside it and
//!   several forms can wait at once. One notice per kind names the newest such form and counts the others.
//! - **The helm is still waiting for the host** (R-JEEEJ). A launch or restart may still happen, so the launcher
//!   leaves off the failure prefix and its notice points to Notifications. A create or restart whose answer was
//!   lost earlier can also take effect, but its notice promises no further report (R-Q8HQG).
//!   Once that reply has come, the window no longer counts the launch as in flight, so New,
//!   another launch and host changes go ahead while the helm may still be creating; a duplicate session is then
//!   possible, an accepted risk like the one around a lost connection (R-DEQC2).
//! - **A Replace with whose new session started** but whose old one could not be removed, or not be confirmed removed
//!   (`HelmMarker::ReplacementExists`), comes back as a refusal does, with the helm's words alone and a notice saying
//!   that the new session started ([`LaunchNotice::ReplacementStarted`]): "Not launched." would invite launching another.
//! - **The YOLO question.** A refusal saying the host asks before YOLO launches (`HelmMarker::YoloConfirmation`) is a
//!   follow-up question, not a failure: the launcher comes back the same way, with the question asked in place
//!   (`view::yolo_question`). If the host changed installation before the reply, the form holds a refusal instead.
//! - **A create in a new environment** (New container, New sandbox) goes to its own route, after the launcher has asked
//!   about a billed one (`view::sandbox_question`), and the helm accepts it (202) once it has admitted the launch,
//!   naming the run its outcome lands on in the pushed host progress (R-74FT7). The launcher
//!   stays hidden and busy, its progress pill up, until that run ends ([`RunWait`]): completed, the new host's session
//!   is read and settled exactly as an ordinary create's reply is, so success opens it under the same rules; failed,
//!   the run's reason comes back in the launcher as a refusal does. It is never opened from the 202 itself, which only
//!   says the launch began. If a completed run's session cannot be found, return the form for first-message
//!   recovery when there is a message. Otherwise there is nothing to open. A failed run the helm marks as ending
//!   without a known result, or a run that goes away, comes back with words saying so, and its notice says to check
//!   Hosts rather than that nothing launched ([`LaunchNotice::EnvironmentUnknown`]).
//! - **A quick launch being prepared** (`view::prepare_unseen`): an unseen draft with intrinsic defaults waits
//!   here while its catalog read is out, before its templates are applied. It counts as busy, as a pending launch does
//!   ([`busy`]): New, Clone and, on the page, the template shortcuts and the sequence prefix wait (R-2TKVM). Then it is
//!   started through [`start`] like any other, or shown ([`reveal_prepared`]) under the same moved-on rule as a
//!   refusal, behind the notice if the user moved on; one that would create a billed sandbox is shown that way to ask
//!   about it first. Its progress clock starts at the press and carries through to the create (R-E733N).
//!
//! The slot's "waiting for the reply" is the hidden launcher's own lifetime, not a copy of the operation store's busy
//! state: the store still says whether the create is in flight. The refusal the launcher shows is its own copy
//! ([`RefusedLaunch`]), since a waiting form outlives the store's. An accepted environment create is the one exception:
//! the store lets go of its key at the 202, and from then on the slot's wait for the run ([`RunWait`]) is the only
//! record that the launch goes on ([`environment_create_running`]). Dismissing a notice withdraws only the notice; the
//! forms behind it stay, and each still comes back through its own action, a New form through a quick launch as well.
//!
//! **Reports while hidden.** A launch that waits two seconds shows the progress pill (`super::pill`) until it settles
//! or returns to the user. The held launcher keeps the deadline across a goal check that needs no answer. A success
//! that does not open its session shows the "Started" report for four seconds instead; its expiry is kept in the slot,
//! and a later success or shortcut refusal replacing it in the layer manager's one launch pill makes that expiry a no-op.

use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::provisioning::{ProvisioningView, RunStatus};
use farhelm_proto::session_requests::{
    CreateSessionBody, EnvironmentCreateBody, ReplaceSessionBody, RestartSessionBody,
};
use farhelm_proto::ui_channel::{
    Availability, Collection, DuplicateIdentityRefusal, HostStateView, HostView, SessionList,
    SessionRow,
};
use farhelm_proto::{FailedRun, InspectResumeGoalBody, ResumeGoalInspection, SessionInfo};
use gpui::{AnyWindowHandle, App, AppContext as _, Entity, EntityId, Global, Window};

use super::custom_registration::deleted_outcome;
use super::draft::{Install, Mode, TextOrigin};
use super::pill::{self, ProgressPill, StartedReport};
use super::view::{Launcher, Shown, show};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::layers::{self, PillId};
use crate::notices::{self, LaunchAction, LaunchNotice, Notice, WaitingLaunch, WaitingReason};
use crate::operations::{self, Command, HelmMarker, OpKey, Outcome, Settled, Work};
use crate::session::{self, ObservingCurrent, PerSession};
use crate::session_list::{self, outcome, replace, selection};
use crate::ticker;
use std::time::SystemTime;

pub(super) mod wake;
mod wake_state;

/// Where launchers that are not drawn are kept, per UI session, so a reset drops them all.
///
/// The two fields keep apart what may happen beside them. `held` is the one launch that is being prepared or waits for
/// its reply: nothing else can launch meanwhile (R-S5F31). `returned` holds the forms whose launch is over and that
/// only wait for the user, which stop nothing but a second form of their own kind ([`blocks_quick_launch`] has the one
/// exception). Keeping a waiting form in `held` would let the next launch replace it, and its draft would be gone.
pub(crate) struct LaunchSlot {
    held: PerSession<Option<Held>>,
    /// Oldest first. There is at most one per action and session, with no cap needed: asking for the same action on the
    /// same session brings its form back instead of opening another ([`open_returned`]).
    returned: PerSession<Vec<Returned>>,
    /// A completed create without a session key leaves no row on which to offer Copy. Keep the submitted
    /// bytes apart from the editable form so Cancel, a later template or another launch cannot erase them.
    unidentified: PerSession<Vec<Unidentified>>,
    /// Button identities stay distinct even across a reset or repeated launches from the same form.
    next_copy: u64,
    /// Expiry for the most recent "Started" or shortcut wait report (R-8WQ97). Kept apart from `held`, since
    /// the report outlives the launcher that launched it.
    started: Option<ticker::Deadline>,
    /// Follows source renames and withdraws the notices when their UI session is gone.
    _following: ObservingCurrent,
}

/// One accepted submission whose session we couldn't identify. The form can change after submission.
pub(super) struct Unidentified {
    pub(super) id: u64,
    pub(super) owner: EntityId,
    pub(super) text: String,
}

/// A form that would have reopened if the user hadn't moved on (R-1ZYR9). It keeps its draft and the result,
/// including any warning that the action may have taken effect, until it is opened or a reset drops it, even
/// if its notice is dismissed.
struct Returned {
    launcher: Entity<Launcher>,
    /// The notice that offers it. Forms of one kind share one notice, which stays while any of them waits
    /// ([`withdraw_idle_notices`]).
    kind: LaunchNotice,
    /// The incomplete quick launch's banner can expire while this form waits.
    reason: WaitingReason,
}

impl Returned {
    /// Offer this form on the notice. Read the source afresh, since it can be renamed while waiting.
    /// Clone's copied title may have stopped applying after a change of repository (R-42FHY).
    fn notice(&self, more: usize, cx: &App) -> WaitingLaunch {
        let launcher = self.launcher.read(cx);
        let (action, name) = match &launcher.draft.mode {
            Mode::New | Mode::Clone { .. } => {
                // A blank name requests a generated one. Keep every space in a nonblank name, as create_request does.
                let name = launcher.draft.shown_name();
                (
                    LaunchAction::Start,
                    (!name.trim().is_empty()).then(|| HostText::from_host(name)),
                )
            }
            Mode::ReplaceWith { .. } => (LaunchAction::Replace, launcher.source_title(cx)),
            Mode::RestartWith(_) => (LaunchAction::Restart, launcher.source_title(cx)),
        };
        WaitingLaunch {
            kind: self.kind,
            form: self.launcher.entity_id(),
            action,
            reason: self.reason,
            detail: match (self.kind, action) {
                (LaunchNotice::MayStillStart, LaunchAction::Restart)
                | (LaunchNotice::EnvironmentUnknown, _) => launcher.refusal_words().cloned(),
                _ => None,
            },
            name,
            more,
        }
    }
}

/// The busy launcher, which is not drawn, and what it waits for.
struct Held {
    launcher: Entity<Launcher>,
    waiting: Waiting,
    /// Tracks both hidden preparation and the create. A wake owns its own immediate pill.
    progress: Option<Progress>,
    /// The run an accepted environment create's outcome lands on, from its 202 until that run ends; `None` for every
    /// other wait. While it is set the launcher still waits for its "reply" ([`Waiting::Reply`]): the launch is not
    /// over, so it stays busy and its progress pill stays up.
    run: Option<RunWait>,
    /// A wake holds the destination and its source through the hidden preparation after connection.
    wake: Option<wake::Wake>,
}

/// One deadline and one pill per press. A goal check and the launch it lets through share both.
struct Progress {
    /// The start of the uninterrupted hidden wait, including a slow checkout.
    since: SystemTime,
    _shows: Option<ticker::Deadline>,
    shown: Option<PillId>,
}

/// An environment create the helm accepted, waiting for its run to end in the pushed host progress (R-74FT7), with what
/// its outcome is settled against: the request as sent, its window, and the press's mark, the same three an ordinary
/// create's reply is settled against.
///
/// Keyed by the run, not by the host alone: the host is new, but matching the run id as well keeps any other run
/// listed under that id from passing for this launch's.
///
/// A wait has no deadline of its own. While the host progress collection is unavailable the run counts as still
/// running ([`run_end`]), so a wait that starts or stays there ends only with a reset.
struct RunWait {
    host: i64,
    run: String,
    sent: Sent,
    window: AnyWindowHandle,
    mark: Mark,
    /// Set once the run has completed and the read of the new host's sessions is out, so the store changes that follow
    /// send no second one.
    reading: bool,
}

/// What an accepted environment create's 202 names: the host the helm registered for the new environment, and the run
/// on it that carries the launch's outcome.
#[derive(serde::Deserialize)]
struct Admitted {
    host_id: i64,
    run_id: String,
}

/// How the run an environment create waits on stands in the store.
enum RunEnd {
    /// Still running, or no host progress has been pushed yet.
    Running,
    /// The launch's session exists on the run's host.
    Completed,
    /// A failed run can still have started a session. The helm supplies the complete message and marks
    /// an unknown outcome so the waiting notice preserves the warning (R-0NTQR).
    Failed { words: HostText, unknown: bool },
    /// The run is not listed though host progress is available, so how the launch ended cannot be learned (R-74FT7,
    /// R-6XCCZ). The helm lists the run before it admits the launch and pushes a command's changes before its reply, so
    /// this holds from the 202 on: a run missing then was never going to appear.
    Lost,
}

/// Why the launcher cannot say how an accepted environment create ended: its run is no longer listed, or the 202 did
/// not name it. Worded as the old app's uncertain environment launch was ("… Check Hosts for the environment before
/// launching again."), since the environment may exist.
const RUN_LOST: &str =
    "Farhelm lost track of this launch. Check Hosts to see if it started before trying again.";

/// A failed run that carries no reason of its own. The helm always words one; this only keeps the launcher from showing
/// an empty sentence if it ever did not. A run whose outcome is unknown says [`RUN_LOST`] instead, which claims no
/// failure.
const RUN_FAILED: &str = "Not launched. Something went wrong starting the session.";

/// What the busy launcher waits for before it is drawn again, joins the waiting forms ([`Returned`]) or is dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Waiting {
    /// A quick launch being prepared out of sight: the launcher's catalog read, before its templates are applied and
    /// it is started or shown (`view::prepare_unseen`). New and, on the page, other shortcuts and the sequence prefix
    /// wait meanwhile, as for a launch in flight.
    Preparing,
    /// The helm's reply to a submission, including any goal inspection before dispatch.
    Reply,
}

/// The slot's entity, shared by launchers from the time they start watching for other launches.
struct Slot(Entity<LaunchSlot>);

impl Global for Slot {}

/// The slot, made on first need. It is an entity rather than plain global state so it can follow the UI session: when a
/// reset drops the forms it kept, the notices offering them have nothing left to open, and go too. It follows the
/// store for an accepted environment create as well, whose outcome arrives as a store change ([`follow_run`]).
/// The exit question observes this entity because the launch can settle without a store push.
pub(crate) fn slot(cx: &mut App) -> Entity<LaunchSlot> {
    if let Some(slot) = cx.try_global::<Slot>() {
        return slot.0.clone();
    }
    let slot = cx.new(|cx| LaunchSlot {
        held: PerSession::default(),
        returned: PerSession::default(),
        unidentified: PerSession::default(),
        next_copy: 0,
        started: None,
        _following: session::observe_current(cx, |slot: &mut LaunchSlot, cx| {
            withdraw_idle_notices(slot.returned.current(cx), cx);
            slot.unidentified.current(cx);
            wake::follow(slot, cx);
            follow_run(slot, cx);
        }),
    });
    cx.set_global(Slot(slot.clone()));
    slot
}

/// Never match a launch by name or parse a session key out of a host's explanation.
fn keep_unidentified(launcher: &Entity<Launcher>, text: String, cx: &mut App) {
    slot(cx).update(cx, |slot, cx| {
        slot.unidentified.current(cx).push(Unidentified {
            id: slot.next_copy,
            owner: launcher.entity_id(),
            text,
        });
        slot.next_copy += 1;
        cx.notify();
    });
}

/// The exit question compares identities as well as counts. A different form or a launch that
/// just finished needs fresh consent, even when the number of first messages stayed the same.
/// The counts are disjoint. The question never receives the text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LauncherLoss {
    open: Option<EntityId>,
    pending: Option<EntityId>,
    returned: Vec<EntityId>,
    unidentified: Vec<u64>,
}

impl LauncherLoss {
    pub(crate) fn is_empty(&self) -> bool {
        self.open.is_none()
            && self.pending.is_none()
            && self.returned.is_empty()
            && self.unidentified.is_empty()
    }

    pub(crate) fn open(&self) -> usize {
        usize::from(self.open.is_some())
    }

    pub(crate) fn pending(&self) -> usize {
        usize::from(self.pending.is_some())
    }

    pub(crate) fn returned(&self) -> usize {
        self.returned.len()
    }

    pub(crate) fn unidentified(&self) -> usize {
        self.unidentified.len()
    }
}

/// Read the raw draft even on Command or with an agent that can't take a prompt.
/// Use the edit origin because different raw values can look identical.
fn edited_prompt<'a>(launcher: &Entity<Launcher>, cx: &'a App) -> Option<(EntityId, &'a str)> {
    let draft = &launcher.read(cx).draft;
    (draft.origins.prompt == TextOrigin::Edited
        && !matches!(draft.mode, Mode::RestartWith(_))
        && !draft.prompt.trim().is_empty())
    .then_some((launcher.entity_id(), &draft.prompt))
}

/// Inspect all three places a draft can live. A waiting form can reopen while another
/// launch is pending. Dismissing a notice leaves the forms behind it intact (R-G2CDR).
///
/// Each unidentified submission has its own immutable copy, even if two launches sent
/// identical text. The same form still holding those bytes adds no loss. If the user has
/// submitted it again, report one matching copy as pending until the launch answers.
pub(crate) fn exit_loss(cx: &App) -> LauncherLoss {
    let copies = unidentified(cx);
    let pending = current_held(cx).and_then(|held| edited_prompt(&held.launcher, cx));
    let matching_copy = |(owner, text): (EntityId, &str)| {
        copies
            .iter()
            .find(|copy| copy.owner == owner && copy.text == text)
            .map(|copy| copy.id)
    };
    let pending_copy = pending.and_then(matching_copy);
    let separate_draft = |launcher: &Entity<Launcher>| {
        let (owner, text) = edited_prompt(launcher, cx)?;
        matching_copy((owner, text)).is_none().then_some(owner)
    };
    let returned = cx
        .try_global::<Slot>()
        .and_then(|slot| slot.0.read(cx).returned.read(cx))
        .into_iter()
        .flatten()
        .filter_map(|form| separate_draft(&form.launcher))
        .collect::<Vec<_>>();
    let pending = pending.map(|(owner, _)| owner);
    // The layer's close observer runs after the update that hid the form. During the
    // handoff the slot already owns it, so the weak handle mustn't count it again.
    let open = cx
        .try_global::<Shown>()
        .and_then(|shown| shown.launcher.upgrade())
        .filter(|launcher| {
            Some(launcher.entity_id()) != pending && !returned.contains(&launcher.entity_id())
        })
        .and_then(|launcher| separate_draft(&launcher));
    LauncherLoss {
        open,
        pending,
        returned,
        unidentified: copies
            .iter()
            .map(|copy| copy.id)
            .filter(|id| Some(*id) != pending_copy)
            .collect(),
    }
}

/// New is the way back after closing a returned form. Clone and Replace with show only their own
/// submissions.
pub(super) fn unidentified(cx: &App) -> &[Unidentified] {
    cx.try_global::<Slot>()
        .and_then(|slot| slot.0.read(cx).unidentified.read(cx))
        .map_or(&[], Vec::as_slice)
}

/// Tell waiting forms and Hosts to check the launch again. Neither the end of a hidden
/// preparation nor the end of a run accepted with a 202 has to settle an operation in the store.
pub(crate) fn observe_slot<V: 'static>(
    cx: &mut gpui::Context<V>,
    changed: impl Fn(&mut V, &mut gpui::Context<V>) + 'static,
) -> gpui::Subscription {
    let slot = slot(cx);
    cx.observe(&slot, move |view, _, cx| changed(view, cx))
}

/// What `launcher` waits for as the current UI session's busy launcher, or `None` if it is not that; without making the
/// slot.
fn waiting(launcher: &Entity<Launcher>, cx: &mut App) -> Option<Waiting> {
    let slot = cx.try_global::<Slot>()?.0.clone();
    slot.update(cx, |slot, cx| {
        slot.held
            .current(cx)
            .as_ref()
            .filter(|held| held.launcher == *launcher)
            .map(|held| held.waiting)
    })
}

/// Whether the launcher is busy for New and the other ways of starting a launch: a launch's create is out, or a quick
/// launch is being prepared (R-S5F31: the launcher stays busy and "cannot accept a second launch or be replaced with
/// another draft"). An environment create stays busy after its 202, until its run ends.
pub(super) fn busy(cx: &App) -> bool {
    current_held(cx).is_some()
}

/// Whether a launch other than `launcher`'s own is busy ([`busy`]). A waiting form can be opened from its notice then,
/// and its Launch waits: sending it would take the slot from the busy launcher, whose reply would find nothing to come
/// back to (R-S5F31). Its own launch does not count, since the same check runs for a hidden launcher that is already in
/// the slot.
pub(super) fn another_busy(launcher: EntityId, cx: &App) -> bool {
    current_held(cx).is_some_and(|held| held.launcher.entity_id() != launcher)
}

/// The reason a host's Suspend and Resume controls wait while this window's launch targets that host.
/// Host registry changes have a separate, window-wide exclusion. A draft for a new environment has no
/// existing destination to hold.
pub(crate) fn host_lifecycle_refusal(host: i64, cx: &App) -> Option<&'static str> {
    targets_host(host, cx)
        .then_some("A session is still starting on this host. Try again once it finishes.")
}

/// Whether the hidden launcher is still submitting a launch to the existing host `host`.
/// A form waiting for the user has released the destination.
fn targets_host(host: i64, cx: &App) -> bool {
    let Some(held) = current_held(cx) else {
        return false;
    };
    if let Some(wake) = &held.wake {
        return wake.install.host == host;
    }
    if held.waiting != Waiting::Reply {
        return false;
    }
    let draft = &held.launcher.read(cx).draft;
    draft.host == Some(host) && draft.target.is_none()
}

/// The UI session's held launcher, if it still owns the slot. Reading an old slot after a reset changes nothing.
fn current_held(cx: &App) -> Option<&Held> {
    cx.try_global::<Slot>()?.0.read(cx).held.read(cx)?.as_ref()
}

/// A wake remains pending until the hidden draft sends its create or comes back. Hosts uses this alongside the
/// create operation because Resume itself has no create in flight.
pub(crate) fn waking(cx: &App) -> bool {
    current_held(cx).is_some_and(|held| held.wake.is_some())
}

/// Whether `launcher`'s own launch is the one waking a host. What a wake holds still (visible-only setup refreshes, the
/// folder its press settled on) is held for that launcher alone, since a waiting form can be open meanwhile.
pub(super) fn wake_holds_launcher(launcher: EntityId, cx: &App) -> bool {
    current_held(cx)
        .is_some_and(|held| held.launcher.entity_id() == launcher && held.wake.is_some())
}

/// A Replace with or Restart with owns its source before it can put the create on that session's operation key.
pub(crate) fn wake_owns_source(key: &str, cx: &App) -> bool {
    current_held(cx)
        .and_then(|held| held.wake.as_ref())
        .is_some_and(|wake| wake.source.as_deref() == Some(key))
}

/// Later preparation callbacks share the held wake's installation check. A stale preview or history callback can
/// run before the slot's observer reacts to a host change.
fn wake_allows_create(launcher: &Entity<Launcher>, cx: &App) -> bool {
    current_held(cx)
        .filter(|held| held.launcher == *launcher)
        .and_then(|held| held.wake.as_ref())
        .is_none_or(|wake| wake.allows_create(cx))
}

/// The run an accepted environment create waits on, by host id and run id, while the slot's launcher waits on one;
/// `None` for every other wait. The progress pill reads it while it draws (`super::pill`), so the slot is its only
/// record.
pub(super) fn followed_run(cx: &App) -> Option<(i64, String)> {
    let slot = cx.try_global::<Slot>()?.0.read(cx);
    let wait = slot.held.read(cx)?.as_ref()?.run.as_ref()?;
    Some((wait.host, wait.run.clone()))
}

/// Whether an environment create the helm accepted is still running, after its 202: what the host registry's side
/// counts as a launch in flight besides the operation store's (`hosts::launch_in_flight`), since the create's
/// operation key clears on the 202 while the launch goes on for minutes. A quick launch still being prepared, which
/// has sent nothing, does not count.
pub(crate) fn environment_create_running(cx: &App) -> bool {
    followed_run(cx).is_some()
}

/// Whether a quick launch must wait (`entry::quick_launch_available`): while the launcher is busy ([`busy`]), or while
/// a New form waits for the user, since a quick launch starts unseen and would go past a refusal the user has not read.
/// The press brings that form back instead (`entry::quick_launch_or_waiting_new`), whether or not its notice was
/// dismissed.
///
/// A waiting Clone, Replace with or Restart with form does not count (R-BSNBS). New does not bring those back, so once
/// their notice was dismissed nothing would tell the user what holds quick launches up.
pub(super) fn blocks_quick_launch(cx: &App) -> bool {
    busy(cx)
        || cx
            .try_global::<Slot>()
            .and_then(|slot| slot.0.read(cx).returned.read(cx))
            .is_some_and(|returned| {
                returned
                    .iter()
                    .any(|form| form.launcher.read(cx).draft.mode == Mode::New)
            })
}

/// Hold `launcher`, a quick launch's that is not drawn, in the slot while it is prepared (`view::prepare_unseen`).
pub(super) fn preparing(launcher: Entity<Launcher>, window: AnyWindowHandle, cx: &mut App) {
    let since = ticker::wall_now(cx);
    let progress = arm_progress(&launcher, window, since, None, None, cx);
    hold(
        Some(Held {
            launcher,
            waiting: Waiting::Preparing,
            progress: Some(progress),
            run: None,
            wake: None,
        }),
        cx,
    );
}

/// Whether the slot still holds `launcher` as being prepared: a reset drops it, and nothing then may act for it.
pub(super) fn still_preparing(launcher: &Entity<Launcher>, cx: &mut App) -> bool {
    waiting(launcher, cx) == Some(Waiting::Preparing)
}

/// Let go of `launcher`, a quick launch's prepared out of sight whose catalog read could not be sent at all, if the slot
/// still holds it so: nothing follows to finish it, and the slot must not stay busy (New refused) until a reset.
pub(super) fn abandon_prepared(launcher: &Entity<Launcher>, window: AnyWindowHandle, cx: &mut App) {
    if still_preparing(launcher, cx) {
        hide_progress(window, cx);
        hold(None, cx);
    }
}

/// Bring back `launcher`, a quick launch's prepared out of sight that did not start (its templates need more choices,
/// were refused, or its draft's own check refused it), as a refused launch comes back: shown in `window` if the user
/// has not moved on since the press (`mark`), otherwise kept as a New form behind the notice that offers it. Nothing
/// happens for a launcher the slot no longer holds as being prepared.
pub(super) fn reveal_prepared(
    launcher: Entity<Launcher>,
    window: AnyWindowHandle,
    mark: Mark,
    cx: &mut App,
) {
    if !still_preparing(&launcher, cx) {
        return;
    }
    hide_progress(window, cx);
    let user_moved_on = focus::has_moved_on(&mark, cx);
    come_back(
        launcher,
        window,
        mark,
        user_moved_on,
        LaunchNotice::NotStarted,
        cx,
    );
}

/// Whether the launch whose reply the window waits for is a quick launch that never showed the launcher
/// (`view::prepare_unseen`): the fact R-PRE6K's naming rule turns on ("When New was never shown and success selects the
/// session, the naming dialog opens"). Revealing the launcher, for a refusal or the draft's own reason, clears it for
/// good, since R-PTJQY gives "no naming dialog for a launch that revealed New".
///
/// For tests: the success path reads the same fact from the launcher it was handed (`settle`), not from the slot.
#[cfg(test)]
pub(crate) fn pending_unseen_quick_launch(cx: &mut App) -> bool {
    let Some(slot) = cx.try_global::<Slot>().map(|slot| slot.0.clone()) else {
        return false;
    };
    slot.update(cx, |slot, cx| {
        slot.held.current(cx).as_ref().is_some_and(|held| {
            held.waiting == Waiting::Reply && held.launcher.read(cx).quick_launch_unseen
        })
    })
}

/// Why Launch waits while one of this window's host-registry changes is in flight, as its hover text and after "Not
/// launched." on a press: R-0762X: "Launches and host-registry changes exclude each other".
/// The old app disabled Launch and New without a reason while its one page-wide operation token was held. Restart and
/// Replace give it too (`crate::session_list::menu::launch_wait`).
pub(crate) const HOST_CHANGE_IN_FLIGHT: &str = "Wait for the host change to finish";

/// Why an accepted launch that was still being prepared, for a wake or for its checkout folder, was dropped when its
/// host's connection went.
pub(super) const HOST_LOST: &str = "The host became unavailable before the session could launch";

/// Put `held` in the slot for the current UI session, or empty it, and notify: a surface drawing New's trigger reads
/// [`super::entry::new_available`] while it draws, and redraws when the slot it read changes.
fn hold(held: Option<Held>, cx: &mut App) {
    if held.is_none() {
        crate::drafts::track_launch(false, cx);
    }
    let previous = slot(cx).update(cx, |slot, cx| {
        let previous = std::mem::replace(slot.held.current(cx), held);
        cx.notify();
        previous
    });
    if let Some(wake) = previous.and_then(|held| held.wake) {
        wake::dismiss(wake, cx);
    }
}

/// What a launcher's main action sends: a create (New and Clone), or Replace with's create followed by its source's
/// delete, which goes through the source's own Replace route and key so that the source's row and header show it as
/// they show a plain Replace (R-FZD2N: Replace with "creates then deletes the source under exactly Replace's contract
/// and failure reporting"), or Restart with's restart of its source with the edited launch, through the source's own
/// Restart route and key for the same reason (R-N3XXK and R-4WWSV give a pending Restart and Replace their row and
/// header states). Requests compare equal when they would send the same thing, which is what an open YOLO question
/// answers for (`view`'s `apply_now`).
#[derive(Clone, PartialEq, Eq)]
pub(super) enum Request {
    Create(CreateSessionBody),
    /// New or Clone into a new disposable environment (New container, New sandbox): a create like [`Request::Create`]
    /// under a fresh launch key, sent to the environment route (`POST /api/environment-sessions`), which answers 202
    /// once it has admitted the launch and lands the outcome on a run in the pushed host progress ([`RunWait`]). A
    /// route of its own rather than a target on the ordinary create, which would run it on an existing machine
    /// (`EnvironmentCreateBody`'s docs).
    Environment(EnvironmentCreateBody),
    Replace {
        /// The source session's key.
        source: String,
        body: ReplaceSessionBody,
    },
    Restart {
        /// The source session's key.
        source: String,
        body: RestartSessionBody,
    },
}

impl Request {
    /// The first folder check may finish during confirmation. It can
    /// add a precondition, never replace the path the user already saw.
    pub(super) fn bind_folder(&mut self, folder: Option<&str>) {
        let create = match self {
            Self::Create(body) => Some(body),
            Self::Replace { body, .. } => body.with.as_mut(),
            Self::Restart { .. } | Self::Environment(_) => None,
        };
        if let Some(body) = create
            && body.expected_cwd.is_none()
        {
            body.expected_cwd = folder.map(str::to_owned);
        }
    }

    /// Restart with can implicitly resume the session's captured conversation. A create, including Replace
    /// with's, can only resume a named one. A new environment has no saved conversations.
    fn goal_check(&self) -> Option<InspectResumeGoalBody<'_>> {
        let request = match self {
            Self::Restart { source, body } => {
                return (body.goal_consent.is_none()
                    && body.with.as_ref()?.harness.requires_goal_inspection())
                .then_some(InspectResumeGoalBody::Restart {
                    session_id: source,
                    request: body,
                });
            }
            Self::Create(body) => body,
            Self::Replace { body, .. } => body.with.as_ref()?,
            Self::Environment(_) => return None,
        };
        (request.goal_consent.is_none()
            && request.conversation.is_some()
            && request.launch.as_ref()?.harness.requires_goal_inspection())
        .then_some(InspectResumeGoalBody::Create { request })
    }

    /// The answer travels with the request it was given for, never with the draft. Even a YOLO retry can
    /// change the launch, so it gets a fresh inspection. Return false if there is no launch to bind it to.
    pub(super) fn answer_goal(&mut self, inspection: ResumeGoalInspection) -> bool {
        let field = match self {
            Self::Restart { body, .. } => &mut body.goal_consent,
            Self::Create(body) => &mut body.goal_consent,
            Self::Replace { body, .. } => {
                let Some(create) = &mut body.with else {
                    return false;
                };
                &mut create.goal_consent
            }
            Self::Environment(_) => return false,
        };
        *field = Some(Box::new(inspection));
        true
    }

    /// The directory a connected managed checkout is about to use. The preview key alone does not identify this
    /// directory because an unnamed checkout may get a different number on its next preview.
    ///
    /// Only an ordinary create starts a connected checkout. A new environment's checkout is previewed only once the
    /// environment connects, and Replace with and Restart with keep the source's folder (the helm refuses a Replace
    /// whose create would start a fresh checkout).
    pub(super) fn checkout_path(&self) -> Option<&str> {
        let Self::Create(create) = self else {
            return None;
        };
        create.github_checkout.as_ref()?;
        Some(&create.cwd)
    }

    /// The failed direct-agent run a Replace with may delete. A YOLO question about this request keeps it, because the
    /// source can fail again while the request is out (R-2PHC8).
    fn failed_run(&self) -> Option<FailedRun> {
        match self {
            Request::Replace { body, .. } => body.failed_run,
            Request::Create(_) | Request::Environment(_) | Request::Restart { .. } => None,
        }
    }

    /// The operation store's key: a fresh launch key for a create, the source's own key for a Replace with or Restart
    /// with, which shares that key's one-request-at-a-time rule and its failure line with the plain Replace and
    /// Restart.
    fn key(&self) -> OpKey {
        match self {
            Request::Create(_) | Request::Environment(_) => OpKey::new_launch(),
            Request::Replace { source, .. } | Request::Restart { source, .. } => {
                OpKey::session(source)
            }
        }
    }

    /// The operation store's work: the sidebar's own Replace and Restart work for the source's requests, so the
    /// source's row and header read them as they read the plain ones.
    fn work(&self) -> Work {
        match self {
            Request::Create(_) | Request::Environment(_) => Work::Launch,
            Request::Replace { .. } => Work::Replace,
            Request::Restart { .. } => Work::Restart,
        }
    }

    /// The command, or `None` for a body that will not encode or a source key that cannot be a path segment, which
    /// the draft's types and the helm's keys rule out.
    fn command(&self) -> Option<Command> {
        match self {
            Request::Create(body) => Some(Command::new(
                Work::Launch,
                Method::Post,
                ApiPath::api(&["sessions"]).ok()?,
                Some(serde_json::to_value(body).ok()?),
                "POST /api/sessions",
            )),
            Request::Environment(body) => Some(Command::new(
                Work::Launch,
                Method::Post,
                ApiPath::api(&["environment-sessions"]).ok()?,
                Some(serde_json::to_value(body).ok()?),
                "POST /api/environment-sessions",
            )),
            Request::Replace { source, body } => Some(Command::new(
                Work::Replace,
                Method::Post,
                ApiPath::api(&["sessions", source.as_str(), "replace"]).ok()?,
                Some(serde_json::to_value(body).ok()?),
                "POST /api/sessions/[session]/replace",
            )),
            Request::Restart { source, body } => Some(Command::new(
                Work::Restart,
                Method::Post,
                ApiPath::api(&["sessions", source.as_str(), "restart"]).ok()?,
                Some(serde_json::to_value(body).ok()?),
                "POST /api/sessions/[session]/restart",
            )),
        }
    }

    /// The session name the request carries, for the progress pill. A restart keeps its session's name and names none,
    /// as the old restart's pill named only the host.
    fn title(&self) -> Option<String> {
        match self {
            Request::Create(body) => body.title.clone(),
            Request::Environment(body) => body.request.title.clone(),
            Request::Replace { body, .. } => body.with.as_ref().and_then(|with| with.title.clone()),
            Request::Restart { .. } => None,
        }
    }

    /// The progress pill's verb (the old `LaunchAction::present`).
    fn verb(&self) -> &'static str {
        match self {
            Request::Create(_) | Request::Environment(_) => "Launching",
            Request::Replace { .. } => "Replacing",
            Request::Restart { .. } => "Restarting",
        }
    }

    /// The source a Replace with replaces or a Restart with restarts; `None` for a create.
    fn source(&self) -> Option<String> {
        match self {
            Request::Create(_) | Request::Environment(_) => None,
            Request::Replace { source, .. } | Request::Restart { source, .. } => {
                Some(source.clone())
            }
        }
    }
}

/// Everything the original press approved. An inspection can return long after the host, draft or source changed.
#[derive(Clone)]
pub(super) struct Submission {
    pub(super) request: Request,
    pub(super) host: HostText,
    pub(super) target: Option<YoloTarget>,
    pub(super) source: super::view::SourceConsent,
    pub(super) confirm_yolo: bool,
}

/// Send the submission for `form` (the open launcher in `window`, or a quick launch's prepared out of sight,
/// `view::prepare_unseen`, whose request is always a create) through the operation store, and hold the launcher in the
/// slot while it is out. `mark` is the user's answer the reply's moved-on check counts from: taken in the handler of
/// the press of Launch (a quick launch's shortcut press), or the last question the user answered.
/// The submission keeps the host's display name for the progress pill and the identity the launcher saw, so a
/// later refusal cannot ask about a replacement installation on the same row.
/// Returns whether an inspection or the launch itself went out. Both need a UI session and a free
/// operation key. Dispatch also needs an encodable request (see [`Request::command`]).
///
/// A Replace with or Restart with also starts the source's waiting line on its row and header
/// (`outcome::start_clock`), as the plain Replace and Restart do.
///
/// The caller closes the launcher's layer once this returns `true`. After an inactive goal check the launcher
/// is already hidden and the same slot keeps it alive through dispatch.
pub(super) fn start(
    form: &mut Launcher,
    submission: Submission,
    mark: Mark,
    window: &mut Window,
    cx: &mut gpui::Context<Launcher>,
) -> bool {
    let launcher = cx.entity();
    if !wake_allows_create(&launcher, cx) {
        return false;
    }
    let Some(operations) = session::current_operations(cx) else {
        return false;
    };
    let request = &submission.request;
    let handle = window.window_handle();
    let settling = launcher.clone();
    let key = request.key();
    let started = if let Some(check) = request.goal_check() {
        let pending = submission.clone();
        crate::session_list::restart::inspect(
            key.clone(),
            request.work(),
            check,
            cx,
            move |reply, cx| inspected(settling, pending, handle, mark, reply, cx),
        )
    } else {
        let Some(command) = request.command() else {
            tracing::warn!("a launch's request could not be put into a command");
            return false;
        };
        // Take the exact text on the wire. The draft can hold a dormant prompt the selected agent won't get.
        let initial = match request {
            Request::Create(body) => body.prompt.clone(),
            Request::Environment(body) => body.request.prompt.clone(),
            Request::Replace { body, .. } => {
                body.with.as_ref().and_then(|create| create.prompt.clone())
            }
            Request::Restart { .. } => None,
        };
        let has_message = initial.as_ref().is_some_and(|text| !text.is_empty());
        let sent = Sent {
            initial,
            lookup_blocked: false,
            exit_host: submission
                .target
                .as_ref()
                .map(|target| (target.installation().host, submission.host.clone())),
            key: key.clone(),
            source: request.source(),
            delete_labels: match request {
                Request::Replace { .. } => session_list::delete_notice::Labels::for_launcher(
                    form.source_title(cx),
                    form.chosen_host(cx),
                ),
                _ => Default::default(),
            },
            work: request.work(),
            target: submission.target,
            checkout_path: request.checkout_path().map(str::to_owned),
            failed_run: request.failed_run(),
        };
        let dispatch = operations.update(cx, |operations, cx| {
            operations.start(&key, command, cx, move |settled, cx| {
                settle(settling, sent, handle, mark, settled, cx)
            })
        });
        if dispatch.is_ok() {
            if has_message {
                crate::drafts::track_launch(true, cx);
            }
            form.launch_sent();
        }
        dispatch
    };
    if let Err(refused) = started {
        // A fresh launch key is never busy and the view refuses a busy source, so only a retired store gets here,
        // which a reset is about to replace.
        tracing::debug!(?refused, "a launch was not sent");
        return false;
    }
    // Only an inactive goal continues a submitted launch without returning the form. The slot already owns
    // the deadline or visible pill, and the source's row and header have been counting from the same press.
    if waiting(&launcher, cx) == Some(Waiting::Reply) {
        return true;
    }
    if let Some(source) = request.source() {
        outcome::start_clock(&source, request.work(), cx);
    }
    // A wake starts a fresh create clock. A quick launch that stayed hidden
    // owns the whole wait, even if the deadline landed just before dispatch.
    let (since, shown) = slot(cx).update(cx, |slot, cx| {
        let now = ticker::wall_now(cx);
        let Some(held) = slot
            .held
            .current(cx)
            .as_mut()
            .filter(|held| held.launcher == launcher)
        else {
            return (now, None);
        };
        if let Some(wake) = &mut held.wake {
            return (now, wake.take_pill());
        }
        if form.quick_launch_unseen
            && held.waiting == Waiting::Preparing
            && let Some(progress) = held.progress.take()
        {
            return (progress.since, progress.shown);
        }
        (now, None)
    });
    let create = (request.verb(), submission.host, request.title());
    let progress = if ticker::wall_now(cx)
        .duration_since(since)
        .unwrap_or_default()
        >= pill::PROGRESS_SHOWS_AFTER
    {
        // We already have the window borrowed. Replace the pill in this frame.
        let (verb, host, title) = create;
        let view = cx.new(|cx| ProgressPill::new(verb, Some(host), title, since, cx));
        Progress {
            since,
            _shows: None,
            shown: layers::show_launch_pill(view.into(), window, cx),
        }
    } else {
        arm_progress(&launcher, handle, since, Some(create), shown, cx)
    };
    hold(
        Some(Held {
            launcher,
            waiting: Waiting::Reply,
            progress: Some(progress),
            run: None,
            wake: None,
        }),
        cx,
    );
    true
}

/// A spending question comes back like any other launch question. A known inactive goal can proceed while
/// the form stays hidden, preserving the original focus mark. Both paths recheck the source immediately before
/// dispatch. A lost inspection reply is safe to retry because inspection starts nothing.
fn inspected(
    launcher: Entity<Launcher>,
    mut submission: Submission,
    window: AnyWindowHandle,
    mark: Mark,
    reply: Result<ResumeGoalInspection, operations::SendFailure>,
    cx: &mut App,
) {
    if waiting(&launcher, cx) != Some(Waiting::Reply) {
        return;
    }
    let moved = focus::has_moved_on(&mark, cx);
    let failure = match reply {
        Ok(answer) if launcher.read(cx).still_applies(&submission, &answer, cx) => {
            if answer.inspection.goal.requires_consent() {
                hide_progress(window, cx);
                launcher.update(cx, |form, _| {
                    form.pending_goal = Some(Box::new((submission, answer)))
                });
                return come_back(launcher, window, mark, moved, LaunchNotice::NotStarted, cx);
            }
            if submission.request.answer_goal(answer)
                && cx
                    .update_window(window, |_, window, cx| {
                        launcher.update(cx, |form, cx| start(form, submission, mark, window, cx))
                    })
                    .unwrap_or(false)
            {
                return;
            }
            HostText::from_host("Farhelm couldn't send the launch. Try again.").into()
        }
        Ok(_) => HostText::from_host(
            "The launch changed while Farhelm checked the goal. Review the settings and try again.",
        )
        .into(),
        Err(failure) => failure,
    };
    hide_progress(window, cx);
    refused(
        launcher,
        RefusedLaunch {
            words: failure.words,
            duplicate_identity: failure.duplicate_identity.map(|duplicate| *duplicate),
            registration: RegistrationFailure::Unrelated,
            may_still_start: false,
            unaccepted: false,
            complete: false,
        },
        LaunchNotice::NotStarted,
        window,
        mark,
        moved,
        cx,
    );
}

/// Preparation has no reliable host until the templates have resolved. Sample
/// its step once at the deadline, so each status is announced just once.
fn arm_progress(
    launcher: &Entity<Launcher>,
    window: AnyWindowHandle,
    since: SystemTime,
    create: Option<(&'static str, HostText, Option<String>)>,
    previous: Option<PillId>,
    cx: &mut App,
) -> Progress {
    let delay = pill::PROGRESS_SHOWS_AFTER.saturating_sub(
        ticker::wall_now(cx)
            .duration_since(since)
            .unwrap_or_default(),
    );
    let launcher = launcher.downgrade();
    let shows = ticker::after(delay, cx, move |cx| {
        let Some(launcher) = launcher.upgrade() else {
            return;
        };
        let (verb, host, title) = match (waiting(&launcher, cx), create) {
            (Some(Waiting::Reply), Some((verb, host, title))) => (verb, Some(host), title),
            (Some(Waiting::Preparing), None) => {
                let form = launcher.read(cx);
                let verb = if form.checkout_launch_waits() {
                    "Preparing checkout"
                } else {
                    "Preparing launch"
                };
                let host = if form.after_reads.is_none() && form.draft.target.is_none() {
                    form.chosen_host(cx)
                        .map(crate::hosts::identity::display_name)
                } else {
                    None
                };
                (verb, host, None)
            }
            _ => return,
        };
        let shown = cx
            .update_window(window, |_, window, cx| {
                let view = cx.new(|cx| ProgressPill::new(verb, host, title, since, cx));
                layers::show_launch_pill(view.into(), window, cx)
            })
            .ok()
            .flatten();
        slot(cx).update(cx, |slot, cx| {
            if let Some(progress) = slot
                .held
                .current(cx)
                .as_mut()
                .and_then(|held| held.progress.as_mut())
            {
                progress.shown = shown;
            }
        });
    });
    Progress {
        since,
        _shows: Some(shows),
        shown: previous,
    }
}

/// Take down the progress pill of the create the slot waits on, if it shows in `window`: its reply has come, whatever
/// it says (R-E733N: the pill "disappears when the launcher returns or closes").
fn hide_progress(window: AnyWindowHandle, cx: &mut App) {
    let shown = slot(cx).update(cx, |slot, cx| {
        slot.held
            .current(cx)
            .as_mut()
            .and_then(|held| held.progress.take())
            .and_then(|progress| progress.shown)
    });
    if let Some(id) = shown {
        let _ = cx.update_window(window, |_, window, cx| layers::hide_pill(id, window, cx));
    }
}

/// The host that received the original launch. Only a verified installation lets an answer outlive a connection.
#[derive(Clone, PartialEq)]
pub(super) enum YoloTarget {
    Installation(Install),
    Connection {
        installation: Install,
        incarnation: u64,
    },
}

impl YoloTarget {
    pub(super) fn of(host: &HostView) -> Self {
        let installation = Install::of(host);
        if super::request::has_checkout_identity(host) {
            Self::Installation(installation)
        } else {
            Self::Connection {
                installation,
                incarnation: host.incarnation,
            }
        }
    }

    pub(super) fn installation(&self) -> &Install {
        match self {
            Self::Installation(install)
            | Self::Connection {
                installation: install,
                ..
            } => install,
        }
    }

    /// A registry row alone cannot prove continuity when it has no verified identity.
    pub(super) fn applies_to(&self, host: &HostView) -> bool {
        if self.installation() != &Install::of(host) {
            return false;
        }
        match self {
            Self::Installation(_) => true,
            Self::Connection { incarnation, .. } => {
                *incarnation != 0
                    && *incarnation == host.incarnation
                    && matches!(host.state, HostStateView::Connected { .. })
            }
        }
    }
}

/// What a sent request's reply is settled against: the key it went under, the session a Replace with or Restart with
/// acts on, and its work.
struct Sent {
    /// Only this submission can supply the recovery copy, even if the user opens another form meanwhile.
    initial: Option<String>,
    /// A filter may hide the new session from its first listing onward. Keep the name
    /// shown at dispatch for Quit and the id for the sidebar. A new environment gets both at lookup.
    exit_host: Option<(i64, HostText)>,
    /// Only the environment lookup includes the blocked mark. Keep it when the sidebar query excludes that row.
    lookup_blocked: bool,
    key: OpKey,
    source: Option<String>,
    /// Replace with can give the replacement a different name. The cleanup notice belongs to the source.
    delete_labels: session_list::delete_notice::Labels,
    work: Work,
    /// A new environment has no host yet. A host's refusal can authorize dispatch only for this original target.
    target: Option<YoloTarget>,
    /// The exact managed checkout the first dispatch targeted, even if reconnecting invalidates its preview.
    checkout_path: Option<String>,
    /// The failed run the request named, if any ([`Request::failed_run`]).
    failed_run: Option<FailedRun>,
}

/// The installation `host`'s registry row names in the current store, if the store lists the host.
fn install_of(host: i64, cx: &App) -> Option<Install> {
    let store = session::current_store(cx)?;
    store
        .read(cx)
        .collections()
        .get::<HostView>(&HostView::key(host))
        .map(Install::of)
}

/// What a refused create says when its host's registry row moved to another installation (or left the registry) while
/// it was out, the old launcher's words. The refusal came from the earlier installation, and its own words could
/// describe a machine the launcher no longer targets, so they are not shown beside a draft that now names another
/// (the old app's "launcher shows a generic refusal after its target changes").
const EARLIER_SETUP_REFUSED: &str = "The previous launch was refused before the host changed.";

/// A lost answer doesn't rule out a session on the earlier installation.
const EARLIER_SETUP_UNCONFIRMED: &str =
    "The host changed before it confirmed the previous launch, so that session may still start.";

/// The earlier installation might still answer. Keep the pointer to Notifications even when the draft's host changed.
const EARLIER_SETUP_WAITING: &str = "The host changed. Farhelm is still waiting for a reply about \
    the previous launch. If it fails or can't be confirmed, Notifications will say why.";

/// `launcher`'s request (`sent`) settled. `mark` is the user's answer the launch counts from (the press of Launch, or the YOLO
/// question's answer), which also reopens the launcher: the layer manager refuses a mark the user moved on from.
///
/// A Replace with's success is plain Replace's ([`replace::settle`]): the source's delete notice goes to the session
/// list's Delete notice band, and the replacement opens only while its source is still the open session (R-T99SW:
/// Replace and Replace with "open the replacement only while their source remains selected"); no "Started" report. A
/// Restart with's success opens nothing ("Restart with never navigates"). It takes the source's recovery card down on
/// the reply as a plain Restart does (R-BQP53), and the pushed list then shows the session running again. Their
/// refusals come back in the launcher as a create's do. The operation store keeps the same words on the source's
/// row, with a shorter explanation for a deleted custom agent.
///
/// An environment create's 202 is not its outcome: the launcher goes on waiting for the run it names
/// ([`wait_for_run`]), and comes back here with the session the run made once it completes ([`completed`]), so its
/// success opens the session under exactly the rules below.
///
/// A launcher the slot no longer holds is left alone: nothing else lets go of a waiting launcher today, but its reply
/// must not act for a launcher something else has since taken over.
fn settle(
    launcher: Entity<Launcher>,
    sent: Sent,
    window: AnyWindowHandle,
    mark: Mark,
    settled: &Settled,
    cx: &mut App,
) {
    if waiting(&launcher, cx) != Some(Waiting::Reply) {
        return;
    }
    // Only an environment create is answered 202: its launch is admitted, not over, so its pill stays up and the
    // launcher stays busy until the run ends.
    if let Outcome::Accepted(body) = &settled.outcome {
        wait_for_run(launcher, body.clone(), sent, window, mark, cx);
        return;
    }
    let Sent {
        initial,
        exit_host,
        lookup_blocked,
        key,
        source,
        delete_labels,
        work,
        target,
        checkout_path,
        failed_run,
    } = sent;
    hide_progress(window, cx);
    // The store counts from when it sent the create; `mark` from the answer that asked for it, which for a create sent
    // after the YOLO question's host write is earlier, and presses made during that write count too.
    let user_moved_on = settled.user_moved_on || focus::has_moved_on(&mark, cx);
    match &settled.outcome {
        Outcome::Done(body) => {
            let host = exit_host.as_ref().map(|(id, _)| *id);
            // A Replace reply flattens the new session into the same shape. Its id, like a create's, is
            // the helm's qualified key. Neither selecting the session nor getting this reply proves delivery.
            if let Some(text) = initial.filter(|text| !text.is_empty()) {
                let Some(Ok(session)) = body.clone().map(serde_json::from_value::<SessionInfo>)
                else {
                    // A completed environment run names its host, but the read that identifies its
                    // session can fail. Keep the submitted form instead of guessing which row owns it.
                    keep_unidentified(&launcher, text, cx);
                    refused(
                        launcher,
                        RefusedLaunch {
                            duplicate_identity: None,
                            words: HostText::from_host(
                                "The session was created, but Farhelm couldn't find it. Your first message is still here if you need to copy it. Check the session list before trying again.",
                            ),
                            registration: RegistrationFailure::Unrelated,
                            may_still_start: true,
                            unaccepted: false,
                            complete: true,
                        },
                        LaunchNotice::SessionUnreadable,
                        window,
                        mark,
                        user_moved_on,
                        cx,
                    );
                    return;
                };
                crate::drafts::keep_launch_message(&session, exit_host, text, cx);
            }
            // Whether New was never shown, which decides naming (`opened`), read from the launcher this reply is for.
            let unseen = launcher.read(cx).quick_launch_unseen;
            hold(None, cx);
            match source {
                Some(source) if work == Work::Replace => {
                    let settled = Settled {
                        outcome: settled.outcome.clone(),
                        user_moved_on,
                    };
                    replace::settle(&source, delete_labels, &settled, cx);
                }
                Some(source) => {
                    crate::session_pane::card::restart_finished(&source, body.as_ref(), cx)
                }
                None => opened(
                    body.clone(),
                    host,
                    lookup_blocked,
                    unseen,
                    user_moved_on,
                    window,
                    cx,
                ),
            }
        }
        // Followed above, on its run.
        Outcome::Accepted(_) => {}
        // The host asks before YOLO launches: not a failure but a follow-up question, which comes back the way a
        // refusal does (R-1ZYR9: "A refused launch or follow-up question restores the same launcher").
        Outcome::Refused(refusal) if refusal.has(HelmMarker::YoloConfirmation) => {
            // The operation store recorded the question's refusal under the request's key, which for a Replace with or
            // Restart with is the source's own: left there, the source's row and header would show it as a failed
            // Replace or Restart, and keep it after a Cancel. The question is the launcher's to show (the old app's
            // "with YOLO cancellation leaves no source failure" cases). A create's key is its own, and nothing else
            // reads it.
            if source.is_some()
                && let Some(operations) = session::current_operations(cx)
            {
                operations.update(cx, |operations, cx| operations.forget(&key, cx));
            }
            launcher.update(cx, |launcher, cx| {
                launcher.yolo_asked(target, checkout_path, failed_run, cx);
            });
            come_back(
                launcher,
                window,
                mark,
                user_moved_on,
                LaunchNotice::NotStarted,
                cx,
            );
        }
        Outcome::Refused(refusal) => {
            // Only the helm's deadline leaves a Restart outstanding. An earlier loss is a marked 500.
            // An unmarked 504 can mean a create lost its answer, but on Restart it means the supervisor
            // itself timed out (R-JEEEJ, R-Q8HQG).
            let waiting = refusal.status == 504 && refusal.has(HelmMarker::HostReplyBound);
            let unaccepted = refusal.has(HelmMarker::CreateUnaccepted);
            let may_still_start = waiting
                || if work == Work::Restart {
                    refusal.status == 500 && refusal.has(HelmMarker::RestartUnconfirmed)
                } else {
                    refusal.status == 504 && !unaccepted
                };
            let moved = source.is_none()
                && target
                    .as_ref()
                    .map(YoloTarget::installation)
                    .is_some_and(|sent| install_of(sent.host, cx).as_ref() != Some(sent));
            let words = if !moved {
                refusal.words.clone()
            } else if waiting {
                HostText::from_host(EARLIER_SETUP_WAITING)
            } else if may_still_start {
                HostText::from_host(EARLIER_SETUP_UNCONFIRMED)
            } else {
                HostText::from_host(EARLIER_SETUP_REFUSED)
            };
            if moved && let Some(operations) = session::current_operations(cx) {
                operations.update(cx, |operations, cx| {
                    operations.note(&key, work, words.clone(), cx)
                });
            }
            let registration_missing =
                work == Work::Restart && refusal.has(HelmMarker::RestartRegistrationMissing);
            if registration_missing && let Some(operations) = session::current_operations(cx) {
                // Restart with holds the tab and ID fixed. The session row can change while the request is
                // out, and the launcher can stay behind a notice, so settle the row from the submitted draft now.
                let draft = &launcher.read(cx).draft;
                let message = deleted_outcome(draft.tab);
                if let Some(id) = draft.restart_custom_id().map(HostText::from_host) {
                    operations.update(cx, |operations, cx| {
                        operations.note_missing_registration(&key, message, id, cx)
                    });
                }
            }
            let replacement_started = refusal.has(HelmMarker::ReplacementExists);
            if replacement_started && let Some(text) = initial.filter(|text| !text.is_empty()) {
                keep_unidentified(&launcher, text, cx);
            }
            let notice = if replacement_started {
                LaunchNotice::ReplacementStarted
            } else if waiting {
                LaunchNotice::StillWaiting
            } else if may_still_start {
                LaunchNotice::MayStillStart
            } else {
                LaunchNotice::NotStarted
            };
            let refused_launch = RefusedLaunch {
                words,
                // The earlier-setup warning replaces the entire refusal, including the ID
                // that could otherwise look like it belongs to the new installation.
                duplicate_identity: if moved {
                    None
                } else {
                    refusal.duplicate_identity.clone()
                },
                registration: if registration_missing {
                    RegistrationFailure::Missing
                } else {
                    RegistrationFailure::Unrelated
                },
                may_still_start,
                unaccepted,
                complete: replacement_started,
            };
            refused(
                launcher,
                refused_launch,
                notice,
                window,
                mark,
                user_moved_on,
                cx,
            );
        }
    }
}

// ---- An accepted environment create, waiting for its run ------------------------------------------------------------

/// `launcher`'s environment create was accepted (202) with `body`, which names the new environment's host and the run
/// on it that carries the launch's outcome: keep the launcher waiting, now for that run ([`RunWait`], which its
/// progress pill reads), and look at the run at once, since the channel pushes what a command changed before its reply
/// (R-6XCCZ). A 202 that names no run cannot be followed, so the launcher comes back saying that how the launch ended
/// is unknown ([`RUN_LOST`]), as for a run that goes away.
fn wait_for_run(
    launcher: Entity<Launcher>,
    body: Option<serde_json::Value>,
    sent: Sent,
    window: AnyWindowHandle,
    mark: Mark,
    cx: &mut App,
) {
    let Some(Admitted { host_id, run_id }) =
        body.and_then(|body| serde_json::from_value::<Admitted>(body).ok())
    else {
        tracing::warn!("an environment create was accepted without naming its run");
        run_failed(
            launcher,
            sent,
            window,
            mark,
            HostText::from_host(RUN_LOST),
            true,
            cx,
        );
        return;
    };
    slot(cx).update(cx, |slot, cx| {
        if let Some(held) = slot.held.current(cx).as_mut() {
            held.run = Some(RunWait {
                host: host_id,
                run: run_id,
                sent,
                window,
                mark,
                reading: false,
            });
        }
        // The pill reads the run as it draws, which its seconds clock makes at least once a second.
        cx.notify();
    });
    slot(cx).update(cx, follow_run);
}

/// Look at the run the slot's launcher waits on, if it waits on one, as the store shows it now: the slot calls this on
/// every store change, and [`wait_for_run`] once as the wait starts. An ended run is settled after this update, since
/// settling updates the slot this runs inside: a failed or vanished run comes back in the launcher ([`run_failed`]),
/// and a completed one has its session read first ([`read_session`]). Either way it is acted on once: a failed run's
/// wait leaves the slot here, and a completed one is marked as read.
fn follow_run(slot: &mut LaunchSlot, cx: &mut gpui::Context<LaunchSlot>) {
    let Some(held) = slot.held.current(cx).as_mut() else {
        return;
    };
    let Some(wait) = held.run.as_mut().filter(|wait| !wait.reading) else {
        return;
    };
    let launcher = held.launcher.clone();
    let (words, unknown) = match run_end(wait, cx) {
        RunEnd::Running => return,
        RunEnd::Completed => {
            wait.reading = true;
            let (host, run) = (wait.host, wait.run.clone());
            let has_message = wait.sent.initial.as_ref().is_some_and(|s| !s.is_empty());
            cx.defer(move |cx| read_session(launcher, host, run, has_message, cx));
            return;
        }
        RunEnd::Failed { words, unknown } => (words, unknown),
        RunEnd::Lost => (HostText::from_host(RUN_LOST), true),
    };
    // A failed run and a lost one come back alike, the lost one as an unknown outcome.
    if let Some(wait) = held.run.take() {
        cx.defer(move |cx| {
            run_failed(
                launcher,
                wait.sent,
                wait.window,
                wait.mark,
                words,
                unknown,
                cx,
            )
        });
    }
}

/// Where `wait`'s run stands in the current store. Before host progress is first pushed, or while its read is failing
/// (the store then keeps the last entries it had, and an absent one proves nothing), the run counts as still running;
/// a run missing from an available collection is gone.
fn run_end(wait: &RunWait, cx: &App) -> RunEnd {
    let Some(store) = session::current_store(cx) else {
        return RunEnd::Running;
    };
    let collections = store.read(cx).collections();
    let available = collections
        .meta(Collection::HostProgress)
        .is_some_and(|meta| meta.availability == Availability::Available);
    let run = collections
        .get::<ProvisioningView>(&HostView::key(wait.host))
        .filter(|run| run.run_id.as_deref() == Some(wait.run.as_str()));
    match run {
        None if available => RunEnd::Lost,
        None => RunEnd::Running,
        Some(run) => match run.status {
            RunStatus::Running => RunEnd::Running,
            RunStatus::Completed => RunEnd::Completed,
            RunStatus::Failed => RunEnd::Failed {
                words: failed_words(run),
                unknown: run.outcome_unknown,
            },
        },
    }
}

/// A failed run's reason: the run's message, which is the whole text to show (R-0NTQR).
fn failed_words(run: &ProvisioningView) -> HostText {
    let fallback = if run.outcome_unknown {
        RUN_LOST
    } else {
        RUN_FAILED
    };
    let words = run
        .message
        .as_deref()
        .filter(|words| !words.trim().is_empty())
        .unwrap_or(fallback);
    HostText::from_host(words)
}

/// Use the original create's sequence for recovery (R-P62NG). Picking the oldest visible row
/// would give a child the launch message if the original disappeared before this read.
/// Keep the row's host name for Quit in case neither pushed list has the new environment yet.
/// Without a message, preserve the launcher's ordinary best-effort navigation.
pub(super) fn environment_session(list: SessionList, has_message: bool) -> Option<SessionRow> {
    let sessions = list.sessions.into_iter();
    if !has_message {
        return sessions.min_by_key(|row| row.info.created_at);
    }
    if list.truncated {
        return None;
    }
    let mut originals = sessions.filter(|row| row.info.creation_seq == Some(1));
    let first = originals.next()?;
    originals.next().is_none().then_some(first)
}

/// The run of `launcher`'s environment create on `host` completed: read the new host's sessions
/// (`GET /api/sessions?host=<host>`, which the helm answers from its cache) and settle the create with the session it
/// made, exactly as an ordinary create's reply is settled ([`settle`]). The pushed session list is not where to look:
/// its filter and cap can leave a session on a new host out, or bring it a push after the run's end (R-HEVXV).
///
/// If the read fails or [`environment_session`] can't identify the owner, [`settle`] returns the form for Copy.
/// A launcher the slot no longer holds waiting on this run (a reset) is left alone.
fn read_session(
    launcher: Entity<Launcher>,
    host: i64,
    run: String,
    has_message: bool,
    cx: &mut App,
) {
    let path = ApiPath::api(&["sessions"])
        .and_then(|path| path.with_query(&[("host", host.to_string().as_str())]));
    let path = match path {
        Ok(path) => path,
        Err(error) => {
            tracing::warn!(%error, "the new environment's session read could not be built");
            completed(launcher, host, &run, None, cx);
            return;
        }
    };
    if has_message {
        crate::drafts::begin_launch_lookup(cx);
    }
    let sent = operations::read::<SessionList>(path, "GET /api/sessions", cx, move |answer, cx| {
        let session = match answer {
            Ok(list) => environment_session(list, has_message),
            Err(reason) => {
                tracing::warn!(reason = %reason.raw(), "the new environment's session could not be read");
                None
            }
        };
        if session.is_none() {
            tracing::warn!(
                host,
                "could not identify the completed environment launch's session"
            );
        }
        completed(launcher, host, &run, session, cx);
    });
    if !sent {
        // No UI session, so a reset is dropping the slot anyway.
        tracing::debug!("the new environment's session read was not sent");
    }
}

/// Settle `launcher`'s environment create on `host`'s run `run`, which completed, with `session`, the session it made,
/// if it was read: through [`settle`], as an ordinary create's reply, so it opens under the same moved-on rule, hands a
/// quick launch never shown to naming, or shows the "Started" report. Nothing happens unless the slot still holds
/// `launcher` waiting on that run.
fn completed(
    launcher: Entity<Launcher>,
    host: i64,
    run: &str,
    session: Option<SessionRow>,
    cx: &mut App,
) {
    let wait = slot(cx).update(cx, |slot, cx| {
        let held = slot.held.current(cx).as_mut()?;
        let ours = held.launcher == launcher
            && held
                .run
                .as_ref()
                .is_some_and(|wait| wait.host == host && wait.run == run);
        if ours { held.run.take() } else { None }
    });
    let Some(RunWait {
        mut sent,
        window,
        mark,
        ..
    }) = wait
    else {
        return;
    };
    let body = session.and_then(|row| {
        sent.exit_host = Some((host, HostText::from_host(row.host_name)));
        sent.lookup_blocked = row.blocked;
        serde_json::to_value(row.info).ok()
    });
    let settled = Settled {
        outcome: Outcome::Done(body),
        // The store's own count ended with the 202; the press's mark carries the moved-on check from here.
        user_moved_on: false,
    };
    settle(launcher, sent, window, mark, &settled, cx);
}

/// An environment create ended without a confirmed session. Keep the draft, recipe and place included.
/// The helm's message (R-0NTQR) or the launcher's own words for a lost run stand alone. If cleanup
/// failed after a lost create reply, the waiting notice needs the whole warning too, since deleting
/// the environment could kill a running session. The create's key keeps the same words as a partial
/// result ([`operations::Operations::note`]).
fn run_failed(
    launcher: Entity<Launcher>,
    sent: Sent,
    window: AnyWindowHandle,
    mark: Mark,
    words: HostText,
    unknown: bool,
    cx: &mut App,
) {
    if waiting(&launcher, cx) != Some(Waiting::Reply) {
        return;
    }
    hide_progress(window, cx);
    if let Some(operations) = session::current_operations(cx) {
        operations.update(cx, |operations, cx| {
            operations.note(&sent.key, sent.work, words.clone(), cx)
        });
    }
    let user_moved_on = focus::has_moved_on(&mark, cx);
    let refused_launch = RefusedLaunch {
        words,
        duplicate_identity: None,
        registration: RegistrationFailure::Unrelated,
        may_still_start: false,
        unaccepted: false,
        complete: true,
    };
    let notice = if unknown {
        LaunchNotice::EnvironmentUnknown
    } else {
        LaunchNotice::NotStarted
    };
    refused(
        launcher,
        refused_launch,
        notice,
        window,
        mark,
        user_moved_on,
        cx,
    );
}

/// A successful create either opens the session and widens the sidebar query as needed (R-C6E1B, R-9DXX9), or
/// leaves the user where they moved to and reports the launch there (R-PZA4M, R-KYPFG). Nothing replaces a
/// launcher while its create is out, so the opening is still current.
///
/// A quick launch whose launcher was never shown (`unseen`) and whose session this opened goes on to naming
/// (`crate::templates::name_quick_launched`), the one hand-off to it: R-PRE6K, "When New was never shown and success
/// selects the session, the naming dialog opens". One the user moved on from keeps its generated name.
fn opened(
    body: Option<serde_json::Value>,
    host: Option<i64>,
    lookup_blocked: bool,
    unseen: bool,
    user_moved_on: bool,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    let Some(Ok(session)) = body.map(serde_json::from_value::<SessionInfo>) else {
        tracing::warn!("a launch succeeded with a reply that does not read as its session");
        return;
    };
    // The pushed row may already have changed status or acquired a blocked mark. A filter can keep it out of
    // the store altogether. Fall back to the create reply or the environment lookup in that case.
    let (host, status, blocked) = session::current_store(cx)
        .and_then(|store| {
            store
                .read(cx)
                .collections()
                .get::<SessionRow>(&session.id)
                .map(|row| (Some(row.host), row.info.status.clone(), row.blocked))
        })
        .unwrap_or((host, session.status, lookup_blocked));
    if !user_moved_on {
        selection::choose(&session.id, cx);
        let _ = cx.update_window(window, |_, window, cx| {
            session_list::reveal_launched(host, &status, blocked, window, cx);
        });
        if unseen {
            crate::templates::name_quick_launched(&session.id, &session.title, window, cx);
        }
        return;
    }
    let _ = cx.update_window(window, move |_, window, cx| {
        // The report keeps what was true as the launch completed. Later filter changes don't rewrite it (R-KYPFG).
        let hidden = session_list::launched_hidden(host, &status, blocked, window, cx);
        let words = HostSentence::new("launch-started-label")
            .text("Started “")
            .host(&HostText::from_host(session.title.as_str()))
            .text(if hidden {
                "” (hidden by current filter)"
            } else {
                "”"
            });
        report(words, window, cx);
    });
}

/// A shortcut may replace an earlier report, but progress and wake own the
/// slot until the corresponding operation hands it off (R-8WQ97).
pub(crate) fn report_wait(reason: &'static str, window: &mut Window, cx: &mut App) {
    if current_held(cx).is_some_and(|held| {
        held.progress
            .as_ref()
            .is_some_and(|progress| progress.shown.is_some())
            || held.wake.as_ref().is_some_and(wake::Wake::showing)
    }) {
        return;
    }
    report(
        HostSentence::new("launch-wait-label").text(reason),
        window,
        cx,
    );
}

/// Expire only this report. A progress deadline can reuse the slot first.
fn report(words: HostSentence, window: &mut Window, cx: &mut App) {
    let view = cx.new(|_| StartedReport { words });
    let shown = layers::show_launch_pill(view.into(), window, cx);
    let window = window.window_handle();
    let Some(id) = shown else {
        return;
    };
    let expiry = ticker::after(pill::STARTED_SHOWS_FOR, cx, move |cx| {
        let _ = cx.update_window(window, |_, window, cx| layers::hide_pill(id, window, cx));
    });
    slot(cx).update(cx, |slot, _| slot.started = Some(expiry));
}

/// Show the reply in the launcher if the user waited. Otherwise keep the draft behind a notice that makes
/// the same distinctions as the launcher's own words (R-Q8HQG).
fn refused(
    launcher: Entity<Launcher>,
    refused_launch: RefusedLaunch,
    notice: LaunchNotice,
    window: AnyWindowHandle,
    mark: Mark,
    user_moved_on: bool,
    cx: &mut App,
) {
    launcher.update(cx, |launcher, cx| launcher.refused(refused_launch, cx));
    come_back(launcher, window, mark, user_moved_on, notice, cx);
}

/// Bring `launcher` back for a reply the user must see (a refusal, a follow-up question), or a quick launch prepared
/// out of sight that did not start ([`reveal_prepared`]): shown in `window` if the user has not moved on since the
/// press (`mark`), otherwise kept among the waiting forms with `notice` offering it. Either way it stops being the
/// busy launcher.
fn come_back(
    launcher: Entity<Launcher>,
    window: AnyWindowHandle,
    mark: Mark,
    user_moved_on: bool,
    notice: LaunchNotice,
    cx: &mut App,
) {
    let shown = !user_moved_on
        && cx
            .update_window(window, |_, window, cx| {
                show(&launcher, &mark, window, cx).is_some()
            })
            .unwrap_or(false);
    if !shown {
        let reason = launcher.read(cx).waiting_reason(cx);
        let form = Returned {
            launcher,
            kind: notice,
            reason,
        };
        let next = slot(cx).update(cx, |slot, cx| {
            let returned = slot.returned.current(cx);
            let more = returned.iter().filter(|form| form.kind == notice).count();
            let next = form.notice(more, cx);
            returned.push(form);
            next
        });
        notices::post(Notice::WaitingLaunch(next.into()), cx);
    }
    hold(None, cx);
}

/// Only the helm's marker (R-Y7NHS) establishes that the registration was missing. A 404 can also
/// mean the session itself was gone. A waiting launcher still owes the user the error after the ID
/// comes back, but the restored registration can already supply capabilities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RegistrationFailure {
    Unrelated,
    Missing,
    Restored,
}

/// A refused launch as the launcher shows it.
#[derive(Clone, Debug)]
pub(super) struct RefusedLaunch {
    /// Why, in the helm's words or the app's own. The launcher keeps its own copy rather than read the operation store,
    /// which has room for one failure per session. A form can wait long after its refusal, and anything started on its
    /// session meanwhile, the other of Replace with and Restart with included, clears the store's words.
    pub(super) words: HostText,
    /// The form needs the same raw values as the session row even after that row's next operation.
    pub(super) duplicate_identity: Option<DuplicateIdentityRefusal>,
    pub(super) registration: RegistrationFailure,
    /// The launch or restart may still happen (R-Q8HQG). A failure prefix would invite another attempt.
    pub(super) may_still_start: bool,
    /// The helm proved this create was never accepted ([`HelmMarker::CreateUnaccepted`]), whatever it was for: nothing
    /// was created. For a managed checkout that means the folder it previewed was taken by another create meanwhile, or
    /// its preview went stale; the launcher then takes a new preview and says nothing was accepted, so the user reviews
    /// the new folder and presses Launch again (R-3AJV4: "If another create wins the displayed path, Launch reports the
    /// conflict and re-previews", never submitting automatically).
    pub(super) unaccepted: bool,
    /// The words stand alone for a failed or lost environment run (R-0NTQR) or a Replace with
    /// whose new session started. Adding "Not launched." would repeat or contradict them.
    pub(super) complete: bool,
}

/// Follow renames and openings without reviving a dismissed notice or scrolling the stack. Only a newly
/// waiting form posts an event. A reset leaves nothing to open and withdraws every such notice.
fn withdraw_idle_notices(returned: &[Returned], cx: &mut App) {
    for notice in notices::posted(cx) {
        let Notice::WaitingLaunch(shown) = &notice else {
            continue;
        };
        let mut forms = returned.iter().rev().filter(|form| form.kind == shown.kind);
        if let Some(first) = forms.next() {
            notices::update_if_posted(first.notice(forms.count(), cx), cx);
        } else {
            notices::withdraw(notice, cx);
        }
    }
}

/// Open the form the notice showed when the user pressed Open launcher. If it has already
/// been opened or lost in a reset, leave every other form alone.
///
/// It works while another launch is busy too, since the user asked for this very form. Its Launch waits then
/// ([`another_busy`]).
pub(crate) fn open_behind(
    notice: LaunchNotice,
    shown: EntityId,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    bring_back(
        |form, _| form.kind == notice && form.launcher.entity_id() == shown,
        window,
        cx,
    )
}

/// Bring back, in `window`, the form waiting for the same action on the same session as `asked` accepts (R-G2CDR), in
/// the handler of that action. Returns `false` when none waits, and the caller then opens a fresh form.
///
/// The match has to be exact. Bringing back whatever waits once let "Replace with…" on one session open another
/// session's form, whose Launch then deleted that other session.
pub(super) fn open_returned(
    asked: impl Fn(&Mode) -> bool,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    bring_back(
        |form, cx| asked(&form.launcher.read(cx).draft.mode),
        window,
        cx,
    )
}

/// Show the newest waiting form `wanted` accepts, take it out of the waiting forms and withdraw its notice if nothing
/// else waits behind it. A form that cannot be shown keeps its place, so its draft is not lost.
fn bring_back(wanted: impl Fn(&Returned, &App) -> bool, window: &mut Window, cx: &mut App) -> bool {
    let Some(slot) = cx.try_global::<Slot>().map(|slot| slot.0.clone()) else {
        return false;
    };
    let launcher = slot.update(cx, |slot, cx| {
        let returned = slot.returned.current(cx);
        returned
            .iter()
            .rev()
            .find(|form| wanted(form, cx))
            .map(|form| form.launcher.clone())
    });
    let Some(launcher) = launcher else {
        return false;
    };
    let mark = Mark::take(cx);
    if show(&launcher, &mark, window, cx).is_none() {
        return false;
    }
    slot.update(cx, |slot, cx| {
        let returned = slot.returned.current(cx);
        returned.retain(|form| form.launcher != launcher);
        withdraw_idle_notices(returned, cx);
        // Quick launches and the Cmd+J list read whether a New form waits.
        cx.notify();
    });
    true
}

/// Restart with can resume without naming a conversation, whereas a fresh create needs no inspection.
/// A named create must carry the observation even when nested inside Replace with.
#[test]
fn a_goal_answer_belongs_to_the_resuming_request_only() {
    use farhelm_proto::{ResumeGoal, ResumeGoalConsent, SessionLaunch};
    use serde_json::json;

    let launch: SessionLaunch = serde_json::from_value(json!({
        "kind": "agent",
        "selection": {"harness": "codex-direct", "permissions": "guarded"},
        "start": ["codex", "--no-daemon", "app-server", "--listen", "stdio://"],
        "resume": null
    }))
    .unwrap();
    let selection = launch.agent_selection().cloned();
    let mut create = CreateSessionBody {
        expected_cwd: None,
        host: Some(1),
        expected_incarnation: Some(2),
        cwd: "/work".into(),
        title: None,
        launch: selection.clone(),
        command: None,
        prompt: None,
        conversation: None,
        confirm_yolo: false,
        github_checkout: None,
        goal_consent: None,
    };
    assert!(Request::Create(create.clone()).goal_check().is_none());
    create.conversation = Some("thread".into());
    let mut replaced = Request::Replace {
        source: "a".into(),
        body: ReplaceSessionBody {
            expected_agent_instance: None,
            with: Some(create.clone()),
            bulk: false,
            confirm_yolo: false,
            settings_from_source: false,
            only_if_nothing_alive: true,
            only_if_agent_ended: false,
            refuse_if_tabs_open: false,
            failed_run: None,
            expected_launch: None,
        },
    };
    let mut named = Request::Create(create.clone());
    let mut restart = Request::Restart {
        source: "a".into(),
        body: RestartSessionBody {
            expected_agent_instance: None,
            with: selection,
            with_command: None,
            bulk: false,
            expected_incarnation: Some(2),
            conversation: None,
            stop_if_running: false,
            confirm_yolo: false,
            goal_consent: None,
        },
    };
    let mut answer = ResumeGoalInspection {
        host: 1,
        incarnation: 2,
        entry_uuid: "entry".into(),
        identity: None,
        inspection: ResumeGoalConsent {
            thread_id: "thread".into(),
            goal: ResumeGoal::Inactive,
            expected_launch: None,
            launch: launch.clone(),
        },
    };
    for request in [&mut named, &mut replaced] {
        let Some(InspectResumeGoalBody::Create { request: preview }) = request.goal_check() else {
            panic!("expected a preview of the named create")
        };
        assert_eq!(preview, &create);
        assert!(request.answer_goal(answer.clone()));
        assert!(request.goal_check().is_none());
    }
    let Request::Replace { body, .. } = replaced else {
        panic!()
    };
    assert_eq!(body.with.unwrap().goal_consent.as_deref(), Some(&answer));
    let Some(InspectResumeGoalBody::Restart {
        session_id,
        request,
    }) = restart.goal_check()
    else {
        panic!("expected a preview of the implicit resume")
    };
    assert_eq!(session_id, "a");
    assert!(request.conversation.is_none());
    answer.inspection.expected_launch = Some(launch);
    assert!(restart.answer_goal(answer.clone()));
    assert!(restart.goal_check().is_none());
    let Request::Restart { body, .. } = restart else {
        panic!()
    };
    assert_eq!(body.goal_consent.as_deref(), Some(&answer));
    assert!(!body.stop_if_running);
}
