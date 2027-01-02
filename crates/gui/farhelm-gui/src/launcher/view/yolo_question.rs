//! The launcher's YOLO question: the inline confirmation it shows when the helm refuses a launch because the host asks
//! before YOLO launches (the refusal's `HelmMarker::YoloConfirmation`).
//!
//! R-1QBY8 and R-V6G9Y, and `CONTRACT/keyboard-focus.md`. Ported from the old app's `yolo_confirm.rs` at
//! reference commit `24bc0580`; the prompt foundation's inline question draws it (its golden `inline-prompt` pictures
//! exactly this question). Here's the TLDR:
//!
//! - **When.** The refused launch comes back as any refusal does (`launcher::launch`): shown again if the user has
//!   not moved on, otherwise offered by the notice. The question is asked when the launcher is next shown, so it opens
//!   in place either way, Cancel holding focus. The helm's own refusal sentence is not shown: it is written for the
//!   command line, and the launcher knows what it sent.
//! - **What it says.** The host, what YOLO means, why this launch is one ([`super::super::yolo::YoloReason`]), and that
//!   nothing has started.
//! - **The answers** name the action ([`YoloVerb`]). Reading and Tab order are Cancel, guarded when offered, permanent,
//!   then one-time. For an explicit YOLO choice on an agent that offers Guarded, the guarded answer switches the draft
//!   to Guarded and launches without YOLO consent or a host write. The outlined permanent answer sets the host to start
//!   YOLO sessions without asking, exactly as the host's settings would, then launches with consent. A failed write
//!   starts nothing and keeps the question up with the reason, or gives the reason in the launcher if an edit has
//!   taken the question away. The one-time answer is filled so the reflex choice changes no host setting.
//! - **While the host write is out**, the launcher holds still: Escape, Close and Cancel keep it open, and Launch does
//!   nothing, so the only launch is the one the answer sends. Edits can retire the question and a reconnect can change
//!   the launch's preconditions. The host-setting answer stays bound to its shown question and launch.
//! - **The hold outlives the question.** An edit retires the question but not its write, so the launcher counts the
//!   writes it started (`Launcher::yolo_writes_in_flight`) and keeps holding until each reply arrives: closing earlier
//!   would drop the launcher before it could say that the host's setting changed, or why it did not (R-JGR7C, R-Y0FQK).
//!   Template shortcuts are the exception: they wait only for the open question's write
//!   ([`Launcher::yolo_question_in_flight`]), because once an edit retired the question its write can no longer launch,
//!   so a template applied meanwhile cannot race it.
//!
//! Plain Replace shares the question and supplies its own actions ([`ReplaceActions`]), among them its own check that
//! the question is still current. Its guarded button composes a guarded replacement when the saved agent offers it.
//!
//! Restart with asks the launcher's question too, offering the guarded answer only while a guarded restart would still
//! change something ([`crate::launcher::draft::LaunchDraft::guarded_still_changes`]).

use farhelm_proto::ui_channel::{HostStateView, HostView};
use farhelm_proto::{
    CommandLaunch, FailedRun, LaunchHarness, LaunchPermission, LaunchSelection, SessionLaunch,
};
use std::rc::Rc;

use gpui::{App, AppContext as _, Context, WeakEntity, Window};

use super::{FailedRunPin, Launcher, Request, SourceConsent};
use crate::components::{HoverHelp, Tier};
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText, Line};
use crate::hosts::identity;
use crate::launcher::draft::{Install, Mode, Tab};
use crate::launcher::entry::{ReplaceActions, ReplaceAnswer};
use crate::launcher::launch::YoloTarget;
use crate::launcher::request::{Refusal, has_checkout_identity};
use crate::launcher::yolo::YoloReason;
use crate::operations::{OpKey, Outcome};
use crate::prompt::{self, Answer, Attempt, Inline, Question};
use crate::session;

/// Freeze the action, host and reason for YOLO at refusal. A later update to the host or the source warning
/// must leave the question about the same launch.
#[derive(Clone, PartialEq)]
pub struct YoloAsk {
    verb: YoloVerb,
    /// The host to stop asking on, for the permanent answer.
    host: i64,
    /// The host the launcher originally dispatched to. Plain Replace owns its retry separately.
    target: Option<YoloTarget>,
    /// A connected checkout's exact path from the refused request, independent of the current preview.
    checkout_path: Option<String>,
    /// Whether the frame with these answers offered automatic allocation after waking the host.
    shown_checkout_wake: bool,
    /// The exact name or alias distinguishes environments made from the same recipe.
    host_name: HostSentence,
    reason: HostSentence,
    /// Whether the guarded alternative is offered.
    pub(in crate::launcher) guarded: bool,
    /// Permission carried through a launch, including a wait for the host setting to save.
    source: Option<SourceConsent>,
    /// Compared only for presentation. The warning can change without changing that permission.
    warning: Option<String>,
    /// The launch shown with this question. The host write can start it only while it still matches.
    shown: Option<ShownYoloLaunch>,
    /// Bind every one-off answer on a connected host to the connection shown, including a Guarded
    /// edit that cancels a waiting template. That edit needs no connection on a sleeping host.
    shown_connection: Option<u64>,
}

/// The launch drawn beside the question, which the permanent answer may start only while the launcher would still
/// start exactly it. A suspended host has no connection to compile a request against, so it gets a snapshot of its
/// own: without one, the permanent answer on a sleeping host could never be current, and it closed with "The launch
/// changed" while the one-time answer beside it woke the host and launched (R-M95NG).
#[derive(Clone, PartialEq)]
pub(super) enum ShownYoloLaunch {
    /// A non-checkout request, compared whole: its pinned connection (`expected_incarnation`) included, so a
    /// reconnect counts only once a frame has shown it.
    Connected(Rc<Request>),
    /// A checkout can be between previews when the user answers. Pin the connection
    /// and draft here. The original path is checked separately, so refreshing a
    /// configuration revision alone cannot invalidate an otherwise identical launch.
    Checkout(u64, Rc<crate::launcher::draft::LaunchDraft>),
    /// A verified installation the press would wake first ([`crate::launcher::draft::LaunchDraft::can_wake`]).
    Wake(Rc<ShownWake>),
}

/// What a wake and the launch after it are built from, short of the connection that does not exist yet.
///
/// An edit retires the question before the snapshot is ever compared, so the fields that earn their place are the
/// ones that change without one: the installation (a host row retargeted at a replacement), the folder (its default
/// settling, or a managed checkout's next allocated name, which is what a sleeping host shows instead of a previewed
/// path) and Restart with's live launch. The compiled agent selection or command is kept as well, so that the
/// snapshot holds the same launch a connected request would carry. The source warning is not here: [`YoloAsk`] binds
/// it from the same frame as this snapshot, and the comparison rebuilds the snapshot from that bound value, so it would
/// only ever be compared with itself. Nor is the checkout wake offer: this variant already requires a wakeable,
/// verified host, so the offer changes only through an edit, and a host that stops being either changes the variant.
#[derive(PartialEq)]
pub(super) struct ShownWake {
    install: Install,
    folder: String,
    live_launch: Option<SessionLaunch>,
    launch: (Option<LaunchSelection>, Option<CommandLaunch>),
}

impl YoloAsk {
    /// Use the source's saved launch to explain a plain Replace refusal.
    /// A saved YOLO choice can be recompiled as Guarded when the harness offers
    /// it. Custom flags and command assertions have no guarded equivalent here.
    pub(in crate::launcher) fn for_stored_launch(
        host: i64,
        host_name: HostSentence,
        launch: &SessionLaunch,
        cx: &App,
    ) -> Self {
        let selection = launch.agent_selection();
        YoloAsk {
            verb: YoloVerb::Replace,
            host,
            target: None,
            checkout_path: None,
            shown_checkout_wake: false,
            host_name,
            reason: yolo_reason(
                YoloReason::of_launch(selection),
                launch.agent_type(),
                launch.custom_agent(),
                cx,
            ),
            guarded: selection.is_some_and(|choice| {
                choice.harness.stored_permission(choice.permissions) == Some(LaunchPermission::Yolo)
                    && choice.harness.offers_permission(LaunchPermission::Guarded)
            }),
            source: None,
            warning: None,
            shown: None,
            shown_connection: None,
        }
    }
}

/// A custom declaration supplies its classification on either tab. Isolate its name and keep the ID as fallback.
fn yolo_reason(
    reason: YoloReason,
    agent: Option<LaunchHarness>,
    id: Option<&str>,
    cx: &App,
) -> HostSentence {
    let line = HostSentence::new("yolo-reason");
    if !agent.is_some_and(LaunchHarness::uses_custom_catalog) {
        return line.text(reason.sentence());
    }
    let Some(id) = id else {
        return line.text("Farhelm treats custom agent launches as YOLO.");
    };
    let name = session::current_store(cx).map_or_else(
        || HostText::from_host(id),
        |store| crate::harness::custom_name(id, store.read(cx).collections()),
    );
    line.text("Farhelm treats launches of ")
        .host(&name)
        .text(" as YOLO.")
}

/// The question's state in the launcher: what it asks about, and the question once asked (`None` until the launcher
/// is next shown, which is when it can take focus in place).
pub(in crate::launcher) struct YoloState {
    ask: YoloAsk,
    inline: Option<Inline<YoloAsk>>,
    /// Starts with the run the refused Replace with named, if it named one.
    failed_run: FailedRunPin,
}

impl YoloState {
    /// The live `source` as this question may act on it: its failed run stays the one the question is about.
    pub(super) fn pin_failed_run(&mut self, source: SourceConsent) -> SourceConsent {
        self.failed_run.apply(source)
    }

    /// Bind the launch and the option to allocate on wake to the frame with the answer and source warning.
    pub(super) fn show_launch(
        &self,
        launcher: &Launcher,
        source: SourceConsent,
        shown_checkout_wake: bool,
        cx: &mut App,
    ) {
        if let Some(inline) = &self.inline {
            let mut ask = self.ask.clone();
            ask.source = Some(source);
            ask.warning = launcher.source_warning(cx);
            ask.shown = launcher.shown_yolo_launch(source, cx);
            ask.shown_connection = launcher
                .chosen_host(cx)
                .filter(|host| matches!(host.state, HostStateView::Connected { .. }))
                .map(|host| host.incarnation);
            ask.shown_checkout_wake = shown_checkout_wake;
            inline.refresh_value(ask, cx);
        }
    }
}

impl YoloAsk {
    /// The checkout folder that every approving answer is held to: the refused request's own, even if a reconnect has
    /// made the form show another one beside the open question.
    fn asked_checkout(&self) -> Option<super::YoloCheckout> {
        let shown_wake = self.shown_checkout_wake;
        let path = self.checkout_path.clone()?;
        Some(super::YoloCheckout { path, shown_wake })
    }
}

/// The action stays fixed for the life of a question. A restart can gain or lose the need to stop work
/// while the user reads it. The live warning beside the answers covers that change (R-6DWQA).
#[derive(Clone, Copy, PartialEq)]
enum YoloVerb {
    Start,
    Restart,
    Replace,
}

impl YoloVerb {
    /// Plain Replace and Replace with offer the same guarded alternative, even though only the latter has a draft.
    fn guarded(self) -> Answer {
        let (label, help) = match self {
            Self::Start => (
                "Start guarded session instead",
                "Start this session in guarded mode instead, where the agent's own safety checks stay on",
            ),
            Self::Restart => (
                "Restart guarded instead",
                "Restart this session in guarded mode instead, where the agent's own safety checks stay on",
            ),
            Self::Replace => (
                "Replace as guarded instead",
                "Replace this session with a fresh one in guarded mode",
            ),
        };
        answer(label, help, Tier::Primary)
    }

    /// The action varies, but the switch that restores confirmation has the same name on every host.
    fn permanent(self) -> Answer {
        let verb = match self {
            Self::Start => "Start",
            Self::Restart => "Restart",
            Self::Replace => "Replace",
        };
        Answer::new(
            format!("{verb}, and don't ask again on this host"),
            HoverHelp::tooltip(format!(
                "{verb} this session and skip future YOLO confirmations on this host. \
                 To require confirmation again, turn off “Start YOLO sessions without asking” \
                 under Permissions in this host's settings."
            )),
            Tier::DangerOutline,
        )
    }

    /// The filled confirmation grants YOLO consent for this launch only.
    fn once(self) -> Answer {
        let (label, help) = match self {
            Self::Start => (
                "Start YOLO session anyway",
                "Start the session in YOLO mode, where the agent acts without asking",
            ),
            Self::Restart => (
                "Restart YOLO session anyway",
                "Restart the session in YOLO mode, where the agent acts without asking",
            ),
            Self::Replace => (
                "Replace as YOLO anyway",
                "Replace this session with a fresh one in YOLO mode, where the agent acts without asking",
            ),
        };
        answer(label, help, Tier::Danger)
    }
}

/// One answer button.
fn answer(label: &'static str, help: &'static str, tier: Tier) -> Answer {
    Answer::new(label, HoverHelp::tooltip(help), tier)
}

/// The words the question shows when the permanent answer's host write fails (the old `stop_asking`): the helm's
/// reason, then what did not happen, because "nothing started and the host still asks" is what the user decides from.
/// "May still ask": a refusal can also be a lost reply to a write that went through, so the host's state is not known.
fn stop_asking_failed(host_name: &HostSentence, words: &HostText) -> HostSentence {
    HostSentence::new("yolo-stop-asking-failed")
        .text("Couldn't update YOLO settings for ")
        .line(&Line::Sentence(host_name.clone()))
        .text(": ")
        .host(words)
        .text(". Nothing was started, and ")
        .line(&Line::Sentence(host_name.clone()))
        .text(" may still ask before YOLO launches.")
}

impl Launcher {
    /// The helm refused this launcher's launch because its host asks before YOLO launches: freeze what the question
    /// will ask about, from the draft that was sent (it has not changed: the launcher is hidden while its create is
    /// out). The question itself is asked when the launcher is next shown ([`Launcher::ask_pending_yolo`]).
    ///
    /// `target`, `checkout_path` and `failed_run` come from the refused request. The source can fail again while the
    /// launcher is hidden, so its failed run cannot be read from the store here.
    pub(in crate::launcher) fn yolo_asked(
        &mut self,
        target: Option<YoloTarget>,
        checkout_path: Option<String>,
        failed_run: Option<FailedRun>,
        cx: &mut Context<Self>,
    ) {
        // An old refusal can arrive after the replacement listing did.
        self.follow_agent(cx);
        if self.agent_changed {
            return;
        }
        self.pressed = false;
        self.refused = None;
        let Some(target) = target.filter(|target| self.matches_yolo_target(target, cx)) else {
            self.yolo_installation_changed(cx);
            return;
        };
        let (selection, agent, id) = match self.draft.tab {
            Tab::Agent => (
                self.draft.agent_selection(),
                self.draft.agent.harness,
                self.draft.agent.custom_agent.as_deref(),
            ),
            Tab::Command => (
                None,
                self.draft.command.agent,
                self.draft.command.custom_agent.as_deref(),
            ),
        };
        let reason = YoloReason::of_launch(selection.as_ref());
        let host_name = self
            .chosen_host(cx)
            .map(|host| identity::full_name("yolo-host", host))
            .unwrap_or_else(|| {
                HostSentence::new("yolo-host").host(&HostText::from_host("this host"))
            });
        self.yolo = Some(YoloState {
            ask: YoloAsk {
                verb: match self.draft.mode {
                    Mode::New | Mode::Clone { .. } => YoloVerb::Start,
                    Mode::RestartWith(_) => YoloVerb::Restart,
                    Mode::ReplaceWith { .. } => YoloVerb::Replace,
                },
                host: target.installation().host,
                target: Some(target),
                checkout_path,
                shown_checkout_wake: false,
                host_name,
                reason: yolo_reason(reason, agent, id, cx),
                guarded: reason.offers_guarded(selection.as_ref())
                    && self.draft.guarded_still_changes(),
                source: None,
                warning: None,
                shown: None,
                shown_connection: None,
            },
            inline: None,
            failed_run: FailedRunPin(failed_run),
        });
        cx.notify();
    }

    /// A refusal or answer from an earlier installation cannot authorize a wake or a launch here.
    pub(super) fn yolo_installation_changed(&mut self, cx: &mut Context<Self>) {
        self.yolo = None;
        self.note = Some(super::Note::StaleAnswer(StaleAnswer::Installation));
        cx.notify();
    }

    /// The answer covered an exact checkout path. Waking the host would let it allocate another one.
    pub(super) fn checkout_wake_changed(&mut self, cx: &mut Context<Self>) {
        self.wake_refused(
            HostSentence::new("launcher-yolo-checkout-wake-changed")
                .text("The host now needs to wake before it can prepare a checkout. Review the current setup before trying again."),
            cx,
        );
    }

    /// A one-off answer can reach the old button before a redraw. R-45WFZ covers changes the prompt has drawn.
    /// Only the launcher can check whether the host now needs waking.
    /// Check before switching to Guarded so a refused launch leaves the draft alone. When a template
    /// waits, the Guarded handler cancels it and returns before submitting. That edit cannot wake
    /// the host even if it fell asleep before redraw. The permanent answer checks the whole launch
    /// before both the write and the retry.
    fn accepts_yolo_destination(
        &mut self,
        ask: &YoloAsk,
        guarded: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.lost_claude_preview(cx) {
            self.launch_dropped(super::Note::StaleAnswer(StaleAnswer::Launch), cx);
            return false;
        }
        let Some(target) = ask
            .target
            .as_ref()
            .filter(|target| self.matches_yolo_target(target, cx))
        else {
            self.yolo_installation_changed(cx);
            return false;
        };
        // A verified installation can reconnect before the launcher draws
        // the change. The retry would otherwise pin that unseen connection.
        let edit_only = guarded && !self.waiting_batches.is_empty();
        if self.chosen_host(cx).is_some_and(|host| {
            matches!(host.state, HostStateView::Connected { .. })
                && (ask.shown_connection != Some(host.incarnation)
                    || (ask.shown.is_none() && !edit_only))
        }) {
            // Save as template can prevent the frame from offering any
            // launch. Show the live reason while it still applies, so closing
            // the panel clears it. Neither case authorizes a retry.
            if ask.shown.is_none() && self.refusal(cx).is_some() && !self.waits_only_for_preview(cx)
            {
                self.drop_waiting_launch(cx);
                self.note = None;
                self.pressed = true;
                cx.notify();
            } else {
                self.launch_dropped(super::Note::StaleAnswer(StaleAnswer::Launch), cx);
            }
            return false;
        }
        if edit_only
            || !self.press_wakes(cx)
            || matches!(&ask.shown, Some(ShownYoloLaunch::Wake(wake)) if &wake.install == target.installation())
        {
            return true;
        }
        self.clear_press_result();
        if self.refusal(cx).is_some() {
            self.drop_waiting_launch(cx);
            self.pressed = true;
            cx.notify();
        } else if ask.checkout_path.is_some() && !ask.shown_checkout_wake {
            self.checkout_wake_changed(cx);
        } else {
            self.launch_dropped(super::Note::StaleAnswer(StaleAnswer::Wake), cx);
        }
        false
    }

    /// Ask the pending YOLO question, now that the launcher is shown again for the user's action at `mark`. Asked once:
    /// a question already asked stays as it is.
    pub(in crate::launcher) fn ask_pending_yolo(
        &mut self,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.yolo.as_mut() else {
            return;
        };
        if state.inline.is_some() {
            return;
        }
        let guarded = state.ask.guarded.then(|| -> GuardedAction {
            let launcher = cx.weak_entity();
            Box::new(move |ask, window, cx| {
                let mark = Mark::take(cx);
                let _ = launcher.update(cx, |launcher, cx| {
                    if !launcher.accepts_yolo_destination(ask, true, cx) {
                        return;
                    }
                    launcher
                        .draft
                        .choose_permissions(Some(LaunchPermission::Guarded));
                    // The answer is an edit too, and an edit that drops a template launches nothing: the user has
                    // to see first that the template is gone (R-4VP47).
                    if !launcher.waiting_batches.is_empty() {
                        launcher.changed(cx);
                        return;
                    }
                    // Changing permission invalidates a managed checkout's preview. The new one has to name the
                    // folder the question was asked about (R-JKVMN).
                    let answer = super::YoloAnswer {
                        consent: None,
                        checkout: ask.asked_checkout(),
                    };
                    let _ = launcher.submit_or_wait_for_preview(
                        Some(answer),
                        ask.source.unwrap_or_default(),
                        mark,
                        window,
                        cx,
                    );
                });
            })
        });
        let owner = launcher_owner(cx.weak_entity());
        state.inline = Some(ask_question(&state.ask, guarded, owner, mark, window, cx));
        cx.notify();
    }

    /// Reserve the notices slot only while the question is open. Closed answers can leave a refusal there.
    pub(in crate::launcher) fn yolo_inline(&self, cx: &App) -> Option<&Inline<YoloAsk>> {
        self.yolo
            .as_ref()
            .and_then(|state| state.inline.as_ref())
            .filter(|inline| inline.is_open(cx))
    }

    /// The launch a press would start now, as the YOLO question binds it ([`ShownYoloLaunch`]): the connected request,
    /// or, for a verified installation the press would wake, its wake snapshot. `None` while the launcher refuses, or
    /// for a host neither connected nor wakeable, or one that reports no installation identity (an answer there covers
    /// only the refusing connection, which a wake ends, R-M95NG).
    pub(super) fn shown_yolo_launch(
        &self,
        source: SourceConsent,
        cx: &App,
    ) -> Option<ShownYoloLaunch> {
        let request = self.request(false, source, cx);
        if request.as_ref().and_then(Request::checkout_path).is_some()
            || self.waits_only_for_preview(cx)
        {
            // Who put the text in a field is no part of the launch. Choosing the typed name again must not make the
            // answer look stale ([`crate::launcher::draft::LaunchDraft::same_choices`]).
            let mut draft = self.draft.clone();
            draft.origins = Default::default();
            return Some(ShownYoloLaunch::Checkout(
                self.chosen_host(cx)?.incarnation,
                Rc::new(draft),
            ));
        }
        if let Some(request) = request {
            return Some(ShownYoloLaunch::Connected(Rc::new(request)));
        }
        if self.refusal(cx).is_some() {
            return None;
        }
        let host = self
            .chosen_host(cx)
            .filter(|host| self.draft.can_wake(host) && has_checkout_identity(host))?;
        // A managed checkout on a sleeping host shows the name it will allocate on wake, not a previewed path.
        let folder = if self.draft.checkout.is_some() {
            self.draft.checkout_title()
        } else {
            self.draft.folder.value().to_owned()
        };
        let launch = match self.draft.tab {
            Tab::Agent => (self.draft.agent_selection(), None),
            Tab::Command => (None, self.draft.command_launch()),
        };
        Some(ShownYoloLaunch::Wake(Rc::new(ShownWake {
            install: Install::of(host),
            folder,
            live_launch: self.live_launch(cx),
            launch,
        })))
    }

    /// Whether `attempt` answered the question this launcher still shows, and not one that an edit has taken away since.
    /// The attempt's own prompt may be updating at this moment, so this compares identities without reading its view.
    fn still_asks(&self, attempt: &Attempt) -> bool {
        self.yolo
            .as_ref()
            .and_then(|state| state.inline.as_ref())
            .is_some_and(|inline| attempt.belongs_to(inline))
    }

    /// Whether a permanent answer's host write is out, during which the launcher refuses to be dismissed, cancelled or
    /// launched. True from the write's start until its reply, even when an edit retired the question that started it
    /// meanwhile: the reply still has to say whether the host's setting changed, and it needs the launcher for that.
    ///
    /// A reset of the connection drops the write's reply, so after one this can stay true for good; that is harmless,
    /// because the reset also closes the launcher whatever its dismissal hook says (R-KD04V) and nothing reuses it.
    pub(in crate::launcher) fn yolo_in_flight(&self, cx: &gpui::App) -> bool {
        self.yolo_writes_in_flight > 0 || self.yolo_question_in_flight(cx)
    }

    /// Whether the open question's own host write is out. Narrower than [`Launcher::yolo_in_flight`]: it turns false
    /// once an edit retires the question, though the write runs on. Template shortcuts wait only for this, since a
    /// retired question's write can no longer launch and so cannot race a template applied meanwhile.
    pub(in crate::launcher) fn yolo_question_in_flight(&self, cx: &gpui::App) -> bool {
        // The inline action also owns the two cancellable preview waits. Neither
        // has a write outstanding, so a template or Reset can still replace the draft.
        !self.checking_setting()
            && self
                .yolo_inline(cx)
                .is_some_and(|inline| inline.in_flight(cx))
    }
}

/// What changed under a question, so that its answer could start nothing: the YOLO question (R-Y0FQK) or the one that
/// offers Restart setup (R-5BEXS). A press that waited for the setup setting is held to the same (R-P8CTX), and uses
/// the setup offer's words. The launcher keeps which one it was and not the finished sentence, because the sentence
/// names the main button, whose name can change while the sentence is shown: Restart with's is "Restart" or "Stop and
/// restart" as its agent stops or starts working (R-V600X).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StaleAnswer {
    /// The host may be another installation now. Both answers explain that in the same words, since only a current
    /// answer can consent for an installation.
    Installation,
    /// The host is the same but the launch is not the one shown with the YOLO question.
    Launch,
    /// The launch is not the one shown with the setup offer or at the press. Its words do not blame the session's
    /// settings, as [`StaleAnswer::Launch`]'s do, because those can be as the user left them: the default folder can
    /// move by itself.
    Setup,
    /// Describe the wake at the time of the refused launch. The alert can outlast the suspension.
    Wake,
    /// A draft or recovery copy appeared after the last warning the user agreed to.
    Draft,
    /// The registered custom agents are not the ones listed then.
    CustomAgents,
    /// A permanent YOLO answer's host write is still out, and no launch may pass it.
    YoloSaving,
}

impl StaleAnswer {
    /// The reason, asking for another press of the main button by its present name, `verb` ([`Launcher::verb`]). A name
    /// of several words is quoted: "press Stop and restart again" reads as two things to do.
    pub(super) fn refusal(self, verb: &str) -> Refusal {
        let button = if verb.contains(' ') {
            format!("\"{verb}\"")
        } else {
            verb.to_owned()
        };
        match self {
            StaleAnswer::Installation => HostSentence::new("launcher-yolo-installation-changed")
                .text("Couldn't verify that this is still the same host. Press ")
                .text(button)
                .text(" again to confirm."),
            StaleAnswer::Launch => HostSentence::new("launcher-yolo-launch-changed")
                .text("Your session settings changed. Review them and press ")
                .text(button)
                .text(" again."),
            StaleAnswer::Wake => HostSentence::new("launcher-wake-changed")
                .text("Launching would have woken the host. Review the current setup and press ")
                .text(button)
                .text(" again."),
            StaleAnswer::Setup => HostSentence::new("launcher-setup-offer-launch-changed")
                .text("The session's setup changed before it could launch. Review it and press ")
                .text(button)
                .text(" again."),
            StaleAnswer::Draft => HostSentence::new("launcher-source-draft-changed")
                .text("This session now has an unsent draft or the only copy of a failed or unconfirmed message. Press Replace again to discard it."),
            StaleAnswer::CustomAgents => HostSentence::new("launcher-setup-offer-agents-changed")
                .text("The list of custom agents changed. Review your agent choice and press ")
                .text(button)
                .text(" again."),
            StaleAnswer::YoloSaving => HostSentence::new("launcher-setup-offer-yolo-saving")
                .text("Farhelm was still saving the host's YOLO setting. Press ")
                .text(button)
                .text(" again once it finishes."),
        }
        .into()
    }
}

/// The outcome of a permanent answer's host write (R-Y0FQK). A saved setting can precede
/// another question, so the notice can't always say that the launch failed.
#[derive(Clone)]
pub(super) enum YoloSettingResult {
    /// The host saved it. These words say nothing about the launch, so they need the lead ("Not launched." or "Restart
    /// error.") to say that it did not go ahead.
    Saved(HostSentence),
    /// Complete on its own. A failed save explains the refusal itself. A successful
    /// save awaiting a preview, wake or goal check cannot yet say whether the session will start.
    Standalone(HostSentence),
}

impl YoloSettingResult {
    /// The notice's words, with `lead` before them where they need it.
    pub(super) fn words(&self, lead: &str) -> HostSentence {
        match self {
            YoloSettingResult::Saved(words) => words.clone().prepend_text(format!("{lead} ")),
            YoloSettingResult::Standalone(words) => words.clone(),
        }
    }
}

/// Plain Replace distinguishes approval for this launch from a saved preference.
/// In the launcher both approvals are bound to the same refused checkout.
enum AnswerKind {
    Once,
    Permanent,
}

/// Send a launch again with consent, for the user's answer at the given mark.
type LaunchAgain = Rc<dyn Fn(&YoloAsk, AnswerKind, Mark, &mut Window, &mut gpui::App)>;

/// Whether this permanent answer's question and shown launch ([`ShownYoloLaunch`]) still match the launcher.
type CurrentQuestion = Rc<dyn Fn(&YoloAsk, &Attempt, &gpui::App) -> bool>;

/// Say why a permanent answer that is no longer current started nothing, and whether its host setting was saved.
type TellStale = Rc<dyn Fn(&YoloAsk, bool, &mut gpui::App)>;

/// Start the guarded launch once, carrying any restart consent from the question.
pub(in crate::launcher) type GuardedAction = Box<dyn FnOnce(&YoloAsk, &mut Window, &mut gpui::App)>;

/// What owns a YOLO question and its launch: the launcher, for its own refused launches, or the sidebar's plain
/// Replace, through `launcher::entry::ask_yolo_for_replace`. Both use the
/// same one-off and permanent YOLO answers.
#[derive(Clone)]
pub(in crate::launcher) struct Owner {
    /// Send the launch again with consent, for the user's answer at the given mark.
    launch: LaunchAgain,
    current: CurrentQuestion,
    /// Leave the explanation of a stale permanent answer where the owner shows its refusals.
    stale: TellStale,
    /// Redraw the owner when the host write starts or fails (the launcher draws its controls busy meanwhile).
    redraw: Rc<dyn Fn(&mut gpui::App)>,
    /// The launcher to hold still while the host write is out.
    launcher: Option<WeakEntity<Launcher>>,
}

impl Owner {
    /// Count a started host write on the launcher, which holds still until [`Owner::write_settled`] for it. Plain
    /// Replace has no launcher to hold.
    fn write_started(&self, cx: &mut App) {
        if let Some(launcher) = &self.launcher {
            let _ = launcher.update(cx, |launcher, cx| {
                launcher.yolo_writes_in_flight += 1;
                // A returned form can predate the user's new tab. The original Replace didn't
                // cover that tab, but this accepted answer can replace the source (R-8E0C9).
                launcher.record_pending_replacement(cx);
                cx.notify();
            });
        }
    }

    /// Release the hold [`Owner::write_started`] took. It goes before the reply's outcome is acted on, so whatever that
    /// outcome draws (a refusal, the saved-setting notice, a launch) already sees the launcher released. Saturating: a
    /// reply can never come without its start, but an underflow here would wrap into a launcher that never closes again.
    fn write_settled(&self, cx: &mut App) {
        if let Some(launcher) = &self.launcher {
            let _ = launcher.update(cx, |launcher, cx| {
                launcher.yolo_writes_in_flight = launcher.yolo_writes_in_flight.saturating_sub(1);
                cx.notify();
            });
        }
    }
}

/// The host refused the setting: put `reason` where the user is looking. That is the question that asked for it, or
/// the launcher itself once an edit has taken that question away (R-Y0FQK), where the prompt would show it to nobody.
/// Plain Replace has no launcher and no draft to edit, so its question is always still there.
fn write_refused(owner: &Owner, attempt: Attempt, reason: HostSentence, cx: &mut App) {
    if let Some(launcher) = &owner.launcher {
        let _ = launcher.update(cx, |launcher, _| {
            if !launcher.still_asks(&attempt) {
                launcher.report_setting(YoloSettingResult::Standalone(reason.clone()));
            }
        });
    }
    attempt.failed(reason, cx);
    (owner.redraw)(cx);
}

/// Report on `launcher` what a stale answer accomplished. Once the host write succeeded, its effect matters even if the
/// launcher would now refuse for a more specific reason. Leave any newer question or pending launch alone. It works
/// even if an edit has retired the old question.
///
/// A draft that arrived during the write blocks replacement even though the launch request still matches.
/// Report the save separately in that case so the user sees both the lasting change and why Replace stopped.
///
/// When nothing was written, there are two kinds of reason. A changed installation or a changed launch is
/// something the answer found out, and stays as a note until the next edit or launch. The launcher's own refusal
/// (Save as template open, a template waiting for the model list, a host change, the source session busy) is drawn
/// the way a refused press draws it, recomputed every frame, so it goes as soon as its cause does.
fn stale_launcher_answer(
    launcher: &WeakEntity<Launcher>,
    ask: &YoloAsk,
    setting_saved: bool,
    cx: &mut App,
) {
    let _ = launcher.update(cx, |launcher, cx| {
        if ask.source.is_some_and(|source| launcher.unwarned_draft(source, cx)) {
            if setting_saved {
                launcher.setting_saved(ask);
            }
            launcher.note = Some(super::Note::StaleAnswer(StaleAnswer::Draft));
        } else if setting_saved {
            launcher.report_setting(YoloSettingResult::Saved(
                HostSentence::new("launcher-yolo-setting-saved-words")
                    .line(&Line::Sentence(ask.host_name.clone()))
                    .text(
                        " will now start YOLO sessions without asking. Your session settings changed while \
                         saving, so review them before launching.",
                    ),
            ));
        } else if !ask
            .target
            .as_ref()
            .is_some_and(|target| launcher.matches_yolo_target(target, cx))
        {
            launcher.note = Some(super::Note::StaleAnswer(StaleAnswer::Installation));
        } else if launcher.refusal(cx).is_some() {
            // The launcher's own refusal (Save as template open, a template waiting, a host change or the source
            // busy) is often transient. Show it the way a refused press does, recomputed every frame, so it goes as
            // soon as its cause does; a frozen note would keep telling the user to close a panel they already
            // closed.
            launcher.pressed = true;
            launcher.note = None;
        } else if launcher.press_wakes(cx) {
            // A newly sleeping host changes what the answer would do even when every
            // setting remains as the user left it.
            launcher.note = Some(super::Note::StaleAnswer(StaleAnswer::Wake));
        } else {
            launcher.note = Some(super::Note::StaleAnswer(StaleAnswer::Launch));
        }
        cx.notify();
    });
}

/// A plain Replace as a question's owner. There is no draft to edit, but the session can change under the question, so
/// whether it is still current and what a stale answer says are the caller's ([`ReplaceActions`]). Nothing of the
/// launcher redraws or holds still.
pub(in crate::launcher) fn replace_owner(actions: ReplaceActions) -> Owner {
    let ReplaceActions {
        send,
        current,
        stale,
    } = actions;
    Owner {
        launch: Rc::new(move |_, kind, mark, window, cx| {
            let answer = match kind {
                AnswerKind::Once => ReplaceAnswer::Once,
                AnswerKind::Permanent => ReplaceAnswer::Permanent,
            };
            send(answer, mark, window, cx);
        }),
        current: Rc::new(move |_, _, cx| current(cx)),
        stale: Rc::new(move |_, setting_saved, cx| stale(setting_saved, cx)),
        redraw: Rc::new(|_| {}),
        launcher: None,
    }
}

/// The launcher as a question's owner. Retry the draft only while it still represents the confirmed launch.
fn launcher_owner(launcher: WeakEntity<Launcher>) -> Owner {
    let (launching, checking, redrawing) = (launcher.clone(), launcher.clone(), launcher.clone());
    let telling = launcher.clone();
    Owner {
        launch: Rc::new(move |ask, kind, mark, window, cx| {
            let _ = launching.update(cx, |launcher, cx| {
                // Saving succeeded independently of any remaining checks before dispatch.
                if let AnswerKind::Permanent = kind {
                    launcher.setting_saved(ask);
                } else if !launcher.accepts_yolo_destination(ask, false, cx) {
                    return;
                }
                if let Some(target) = ask.target.clone() {
                    let checkout = ask.asked_checkout();
                    launcher.submit_or_wait_for_preview(
                        Some(super::YoloAnswer {
                            consent: Some(target),
                            checkout,
                        }),
                        ask.source.unwrap_or_default(),
                        mark,
                        window,
                        cx,
                    );
                }
            });
        }),
        current: Rc::new(move |ask, attempt, cx| {
            checking.upgrade().is_some_and(|launcher| {
                let launcher = launcher.read(cx);
                let source = ask.source.unwrap_or_default();
                launcher.still_asks(attempt)
                    && !launcher.unwarned_draft(source, cx)
                    && ask
                        .target
                        .as_ref()
                        .is_some_and(|target| launcher.matches_yolo_target(target, cx))
                    && ask.shown.is_some()
                    && launcher.shown_yolo_launch(source, cx) == ask.shown
            })
        }),
        stale: Rc::new(move |ask, setting_saved, cx| {
            stale_launcher_answer(&telling, ask, setting_saved, cx);
        }),
        redraw: Rc::new(move |cx| {
            let _ = redrawing.update(cx, |_, cx| cx.notify());
        }),
        launcher: Some(launcher),
    }
}

/// Ask the YOLO question for `ask` inline, for the user's action at `mark`: the one-off answer and the permanent
/// answer launch through `owner`, and `guarded`, when given, is the guarded alternative's action.
pub(in crate::launcher) fn ask_question(
    ask: &YoloAsk,
    guarded: Option<GuardedAction>,
    owner: Owner,
    mark: &Mark,
    window: &mut Window,
    cx: &mut gpui::App,
) -> Inline<YoloAsk> {
    let launch = owner.launch.clone();
    prompt::ask_inline(
        question(ask, guarded, owner),
        mark,
        move |ask: YoloAsk, window, cx| {
            let mark = Mark::take(cx);
            launch(&ask, AnswerKind::Once, mark, window, cx);
        },
        window,
        cx,
    )
}

/// The question for `ask`. Its one-off answer is the confirmation, whose action [`ask_question`] supplies.
fn question(ask: &YoloAsk, guarded: Option<GuardedAction>, owner: Owner) -> Question<YoloAsk> {
    let launcher = owner.launcher.as_ref().map(|entity| entity.entity_id());
    let starting = |button| super::launch_answer(button, launcher);
    let mut question = Question::new(
        "Confirm YOLO launch",
        starting(ask.verb.once()),
        ask.clone(),
    )
    .summary(
        HostSentence::new("yolo-consequence")
            .text("In YOLO mode, the agent runs on ")
            .line(&Line::Sentence(ask.host_name.clone()))
            .text(" without approval prompts, classifiers, AI reviewers, or sandbox checks."),
    )
    // Its own element, so the reason can be found by its id (a plain line's id is made of its words).
    .line(ask.reason.clone())
    .line(
        HostSentence::new("yolo-asks")
            .line(&Line::Sentence(ask.host_name.clone()))
            .text(" asks before every YOLO launch. Nothing has been started."),
    )
    .cancel_answer(answer(
        "Cancel",
        "Cancel: go back without starting anything",
        Tier::Neutral,
    ));
    if let Some(guarded) = guarded {
        question = question.alternative(starting(ask.verb.guarded()), move |ask, window, cx| {
            guarded(&ask, window, cx)
        });
    }
    question
        .fallible_alternative(
            starting(ask.verb.permanent()),
            move |ask: YoloAsk, attempt: Attempt, window, cx| {
                Permanent {
                    ask,
                    attempt,
                    owner: owner.clone(),
                    saved: false,
                }
                .resume(Mark::take(cx), window, cx)
            },
        )
        .starts_on_cancel()
        .loud()
}

/// The permanent answer owns one fallible attempt across both preview checks.
/// Keep the answer press's mark through every wait, including the settings write.
pub(super) struct Permanent {
    ask: YoloAsk,
    attempt: Attempt,
    owner: Owner,
    saved: bool,
}

impl Permanent {
    /// A retired preview cannot send anything. Settle the inline action before
    /// releasing its owner, even if an edit has already removed the question.
    pub(super) fn cancel(self, cx: &mut App) {
        self.attempt.succeeded(cx);
    }

    /// Recheck the original frame before either side effect. A reconnect can
    /// supply a fresh preview, but never a fresh grant for a different folder.
    pub(super) fn resume(self, mark: Mark, window: &mut Window, cx: &mut App) {
        let Self {
            ask,
            attempt,
            owner,
            saved,
        } = self;
        if let Some(path) = ask.checkout_path.as_deref()
            && let Some(entity) = owner.launcher.as_ref().and_then(WeakEntity::upgrade)
        {
            let launcher = entity.read(cx);
            let live = launcher.still_asks(&attempt)
                && ask
                    .target
                    .as_ref()
                    .is_some_and(|target| launcher.matches_yolo_target(target, cx));
            if live && launcher.waits_only_for_preview(cx) && (owner.current)(&ask, &attempt, cx) {
                entity.update(cx, |launcher, cx| {
                    if saved {
                        launcher.setting_saved(&ask);
                    }
                    launcher.wait_for_setting_preview(
                        Box::new(Self {
                            ask,
                            attempt,
                            owner,
                            saved,
                        }),
                        mark,
                        window,
                        cx,
                    )
                });
                return;
            }
            // The preview may have settled before the write reply. Report the same
            // reason in either order, including a taken name that advanced the draft
            // before the next candidate's preview was requested.
            let advanced = matches!(&ask.shown, Some(ShownYoloLaunch::Checkout(_, draft))
                if draft.checkout_title() != launcher.draft.checkout_title());
            let (moved, failure) = match launcher.preview_answer(cx) {
                Some(Err(error)) => (
                    false,
                    Some(super::folder_read_error("launcher-checkout-dropped", error)),
                ),
                Some(Ok(preview)) => (preview.binding.cwd != path, None),
                None => (false, None),
            };
            if live && (advanced || moved || failure.is_some()) {
                attempt.succeeded(cx);
                entity.update(cx, |launcher, cx| {
                    if let Some(reason) = failure {
                        launcher.wake_refused(reason, cx);
                    } else {
                        launcher.checkout_changed(cx);
                    }
                    if saved {
                        launcher.setting_saved(&ask);
                    }
                });
                return;
            }
        }
        if !(owner.current)(&ask, &attempt, cx) {
            attempt.succeeded(cx);
            (owner.stale)(&ask, saved, cx);
        } else if saved {
            attempt.succeeded(cx);
            (owner.launch)(&ask, AnswerKind::Permanent, mark, window, cx);
        } else {
            stop_asking_then_launch(ask, attempt, owner, mark, window, cx);
        }
    }
}

impl Launcher {
    /// A reply can arrive after an edit retired the question. Compare future edits
    /// to the draft at disclosure, not the earlier one that requested the write.
    fn report_setting(&mut self, result: YoloSettingResult) {
        self.yolo_setting_result = Some((Box::new(self.draft.clone()), result));
    }

    /// Keep the host-wide change visible beside the reason the session did not start.
    fn setting_saved(&mut self, ask: &YoloAsk) {
        self.report_setting(YoloSettingResult::Standalone(
            HostSentence::new("launcher-yolo-setting-saved-words")
                .line(&Line::Sentence(ask.host_name.clone()))
                .text(" will now start YOLO sessions without asking."),
        ));
    }
}

/// The permanent answer: set the host to start YOLO sessions without asking (the host settings' own command, on the
/// host's key, as its switch sends it), and only when that succeeds launch with consent through `owner`, if its
/// question is still current. A failed or refused write starts nothing and keeps the question up with the reason, or
/// gives the reason in the launcher if an edit has taken the question away ([`write_refused`]).
fn stop_asking_then_launch(
    ask: YoloAsk,
    attempt: Attempt,
    owner: Owner,
    mark: Mark,
    window: &mut Window,
    cx: &mut gpui::App,
) {
    let (Some(operations), Ok(command)) = (
        session::current_operations(cx),
        crate::hosts::start_yolo_without_asking_command(ask.host),
    ) else {
        let reason = HostText::from_host("the request could not be sent");
        attempt.failed(stop_asking_failed(&ask.host_name, &reason), cx);
        return;
    };
    let handle = window.window_handle();
    // The attempt settles from the write's reply; a write the store refuses to start settles it at once instead.
    let pending = Rc::new(std::cell::Cell::new(Some(attempt)));
    let settling = pending.clone();
    let on_reply = owner.clone();
    let answered = ask.clone();
    let started = operations.update(cx, |operations, cx| {
        operations.start(
            &OpKey::host(&HostView::key(ask.host)),
            command,
            cx,
            move |settled, cx| {
                let Some(attempt) = settling.take() else {
                    return;
                };
                on_reply.write_settled(cx);
                match &settled.outcome {
                    Outcome::Refused(refusal) => {
                        // The old answer trimmed the helm's closing period, which the sentence supplies itself.
                        let words = HostText::from_host(refusal.words.raw().trim_end_matches('.'));
                        let reason = stop_asking_failed(&answered.host_name, &words);
                        write_refused(&on_reply, attempt, reason, cx);
                    }
                    Outcome::Done(_) | Outcome::Accepted(_) => {
                        let _ = cx.update_window(handle, |_, window, cx| {
                            Permanent {
                                ask: answered,
                                attempt,
                                owner: on_reply,
                                saved: true,
                            }
                            .resume(mark, window, cx)
                        });
                    }
                }
            },
        )
    });
    match started {
        Err(not_started) => {
            // A write that never started holds nothing: only a started one is counted, so there is nothing to release.
            if let Some(attempt) = pending.take() {
                // The store's one wording for a busy key, its closing period dropped for the sentence's own.
                let reason = match not_started {
                    crate::operations::NotStarted::Busy(_) => {
                        crate::operations::NotStarted::BUSY_REASON.trim_end_matches('.')
                    }
                    crate::operations::NotStarted::Retired
                    | crate::operations::NotStarted::Path(_) => "the request could not be sent",
                };
                attempt.failed(
                    stop_asking_failed(&ask.host_name, &HostText::from_host(reason)),
                    cx,
                );
            }
        }
        Ok(()) => {
            // The reply arrives from a later task, never inside `start`, so this count always precedes its release.
            owner.write_started(cx);
            // The owner may draw itself busy while the write is out; the question refreshes only itself.
            (owner.redraw)(cx);
        }
    }
}
