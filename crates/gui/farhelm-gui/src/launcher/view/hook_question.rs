//! The launcher asks for lasting consent only after a deliberate pick and a successful read of an off switch.
//! An accepted setting write belongs to the helm. Its launch continuation belongs to the draft that was answered.
//!
//! The read is short but not instant, and Enter on an agent button both picks the agent and presses Launch. Such a press
//! is kept until the read ends ([`HookQuestion::press`]): with nothing to ask it launches, and a question replaces it.

use std::{cell::Cell, rc::Rc};

use farhelm_proto::LaunchTarget;
use farhelm_proto::ui_channel::{HostStateView, PREFERENCES_KEY, Preferences};
use gpui::{App, AppContext as _, Context, WeakEntity, Window};

use super::model_field::RetryAfter;
use super::yolo_question::StaleAnswer;
use super::{FailedRunPin, Launcher, Note, SourceConsent};
use crate::components::{HoverHelp, Tier};
use crate::focus::Mark;
use crate::hook_setup::HookAgent;
use crate::host_text::HostSentence;
use crate::launcher::draft::{FolderDefault, Install, LaunchDraft, Mode, Tab};
use crate::launcher::request::Preview;
use crate::operations::{OpKey, Outcome};
use crate::prompt::{self, Answer, Attempt, Inline, Question};
use crate::session;

/// A read and its resulting question share the pick number. A slow reply cannot answer a later pick of the same agent.
pub(super) struct HookQuestion {
    agent: HookAgent,
    tab: Tab,
    pick: u64,
    inline: Option<Inline<HookAnswer>>,
    /// Empty until the question itself opens. Before that nothing has been asked about the source.
    failed_run: FailedRunPin,
    /// The last launch pressed while the read was out. Always `None` once the question is open.
    press: Option<PressDuringRead>,
}

/// A press of Launch that came while the setup setting was still being read. It covers the launch the user saw when
/// pressing and nothing else, as an answer to the question does, so it can neither stop a source nor start in a place
/// the user was not shown.
struct PressDuringRead {
    /// The draft as pressed. An edit is noticed by comparing with it, because the user pressing another key or choosing
    /// the same agent again also goes through the launcher's edit path and must not cancel the launch.
    draft: Box<LaunchDraft>,
    /// `None` only if the destination could not be named although the draft was ready, which then launches nothing.
    shown: Option<ShownHookLaunch>,
    /// The press itself, from which the launch and the question both judge whether the user has moved on.
    mark: Mark,
}

/// The setting can save even when the displayed draft cannot launch. The launch half of an answer belongs to the
/// destination, source warning and list of custom agents shown together when the user pressed it.
#[derive(Clone, PartialEq)]
pub(super) struct HookAnswer {
    agent: HookAgent,
    /// A changed warning restarts the presentation wait even when the launch is unavailable.
    warning: Option<String>,
    shown_launch: Option<ShownHookLaunch>,
}

/// A launch that was available in the frame with the hook question. A resumable host can be available before it has
/// a connection, so a compiled request alone cannot record that a wake was offered.
#[derive(Clone, PartialEq)]
struct ShownHookLaunch {
    source: SourceConsent,
    destination: HookDestination,
    /// Kept with the answer rather than read from the list's own frame ([`Launcher::custom_chips_changed`]). That one
    /// asks whether the list drawn last was on screen, so it would also refuse an answer whose list changed and changed
    /// back during the save, although the list is again the one the user saw.
    custom_agents: Option<Vec<String>>,
}

/// Use the actual placement for a new environment. An existing host's ordinary folder follows its default until the
/// user edits it. A managed checkout uses its previewed directory, or its naming policy when the host needs a wake.
#[derive(Clone, PartialEq)]
enum HookDestination {
    Disposable(LaunchTarget),
    Host {
        installation: Install,
        checkout: bool,
        folder: String,
        folder_default: Option<FolderDefault>,
        can_wake: bool,
    },
}

impl HookQuestion {
    /// The live `source` as an open question may act on it: its failed run stays the one the question is about. While
    /// the settings read is still out there is no question, and `source` passes through.
    pub(super) fn pin_failed_run(&mut self, source: SourceConsent) -> SourceConsent {
        if self.inline.is_none() {
            return source;
        }
        self.failed_run.apply(source)
    }

    /// An answer can launch even when the footer cannot. Wait for a dropped template
    /// notice or a recent fill even if the question's own words stayed the same (R-5BEXS, R-Q6GC6).
    pub(super) fn wait_for_frame(&self, cx: &mut App) {
        if let Some(inline) = &self.inline {
            inline.wait_for_frame(cx);
        }
    }

    /// Keep the unanswered question in step with the launch drawn beside it. A save in flight keeps the earlier
    /// snapshot even if a read settles in the meantime.
    pub(super) fn show_launch(
        &self,
        launcher: &Launcher,
        source: SourceConsent,
        ready: bool,
        cx: &mut App,
    ) {
        if let Some(inline) = &self.inline {
            let shown_launch =
                ready
                    .then(|| launcher.hook_destination(cx))
                    .flatten()
                    .map(|destination| ShownHookLaunch {
                        source,
                        destination,
                        custom_agents: launcher.listed_custom_agents(cx),
                    });
            inline.refresh_value(
                HookAnswer {
                    agent: self.agent,
                    warning: launcher.source_warning(cx),
                    shown_launch,
                },
                cx,
            );
        }
    }
}

/// Each tab retains its own agent choice while another tab is active.
fn offer_slot(tab: Tab) -> usize {
    match tab {
        Tab::Agent => 0,
        Tab::Command => 1,
    }
}

impl Launcher {
    /// Describe an available launch after the caller settles its default folder and checks its refusals. Use the
    /// presented path for a connected checkout. A sleeping checkout instead shows the name it will allocate on wake.
    fn hook_destination(&self, cx: &App) -> Option<HookDestination> {
        Some(if let Some(target) = &self.draft.target {
            HookDestination::Disposable(target.clone())
        } else {
            let host = self.chosen_host(cx)?;
            let can_wake = self.draft.can_wake(host);
            let checkout = self.draft.checkout.is_some();
            let folder = if !checkout {
                self.draft.folder.value().to_owned()
            } else if can_wake {
                self.draft.checkout_title()
            } else if let Preview::Ready(preview) = self.checkout_preview(cx) {
                preview.binding.cwd.clone()
            } else {
                return None;
            };
            HookDestination::Host {
                installation: Install::of(host),
                checkout,
                folder,
                // History can settle the retained default while an explicitly chosen folder stays ready.
                folder_default: self
                    .draft
                    .folder_is_the_default()
                    .then_some(self.draft.folder_default),
                can_wake,
            }
        })
    }

    /// Whether an answer, or a press that waited for the read, may launch a draft that could launch now: the permission to
    /// stop or replace the source that was shown with it, or what stops the launch. Both cover the launch shown with them
    /// and nothing else (R-5BEXS, R-P8CTX), so a draft that could not launch in that frame counts as changed.
    fn answered_launch(
        &self,
        shown: Option<ShownHookLaunch>,
        cx: &App,
    ) -> Result<SourceConsent, StaleAnswer> {
        let destination = self.hook_destination(cx);
        let shown = shown
            .filter(|shown| destination.as_ref() == Some(&shown.destination))
            .ok_or(StaleAnswer::Setup)?;
        if shown.source.agent_revision != self.agent_revision {
            return Err(StaleAnswer::Setup);
        }
        if shown.custom_agents != self.listed_custom_agents(cx) {
            Err(StaleAnswer::CustomAgents)
        } else if self.unwarned_draft(shown.source, cx) {
            // Report the completed setup write even when the new draft blocks replacement.
            Err(StaleAnswer::Draft)
        } else if self.yolo_in_flight(cx) {
            // The save and the read that opens this question answer in the order they were sent, so the two do not
            // overlap today. The check keeps a launch from passing that save should their order change (R-JGR7C).
            Err(StaleAnswer::YoloSaving)
        } else {
            Ok(shown.source)
        }
    }

    /// An edit can replace either tab's choice, including the one hidden behind the active tab.
    fn hook_agent(draft: &LaunchDraft, tab: Tab) -> Option<HookAgent> {
        let harness = match tab {
            Tab::Agent => draft.agent.harness,
            Tab::Command => draft.command.agent,
        };
        harness.and_then(HookAgent::for_harness)
    }

    fn hook_hint_dismissed(&self, agent: HookAgent, cx: &App) -> bool {
        self.store
            .read(cx)
            .collections()
            .get::<Preferences>(PREFERENCES_KEY)
            .and_then(|prefs| agent.dismissal(prefs))
            == Some(true)
    }

    /// Recheck an unanswered offer when a tab brings back the same agent. Old replies stay retired.
    pub(super) fn switch_tab(&mut self, tab: Tab, window: &mut Window, cx: &mut Context<Self>) {
        let previous = self.draft.tab;
        self.draft.choose_tab(tab);
        // A click or Space can expose a different launch just before Enter.
        if self.draft.tab != previous {
            self.launch_revision += 1;
        }
        self.changed(cx);
        // Model text kept while the Command tab was shown was not tried there.
        self.retry_typed_model(RetryAfter::UserAction, window, cx);
        if self.draft.tab != previous {
            self.recheck_hook_on_return(Mark::take(cx), window, cx);
        }
    }

    /// Undo can restore a choice on the already visible tab. A hidden choice
    /// waits here until its tab returns. Neither can reuse the old read.
    pub(super) fn recheck_hook_on_return(
        &mut self,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tab = self.draft.tab;
        if self.hook_offer_on_return[offer_slot(tab)].is_some() {
            self.check_hook_question_since(mark, window, cx);
        }
    }

    /// A read alone does not promise a launch. Only a press accepted during the read
    /// needs an explanation when a later press supersedes it.
    pub(super) fn press_waits_for_read(&self) -> bool {
        self.hook_question
            .as_ref()
            .is_some_and(|state| state.press.is_some())
    }

    /// Check once per explicit choice. A failed read leaves ordinary launching available and never offers a write.
    ///
    /// Asks nothing while a launch waits for its checkout folder. A real change of agent has ended that launch by now
    /// ([`Launcher::cancel_changed_checkout_launch`]), so this press chose what was already chosen. The waiting launch
    /// goes out by itself, past any question opened here, which must not happen (R-MDAXG).
    ///
    /// Nor does it start over while a launch waits for the read already out. A real change has ended that launch too
    /// ([`Launcher::cancel_changed_press`]), so the read out is the one for this choice, and starting another would lose
    /// the press.
    pub(super) fn check_hook_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.check_hook_question_since(Mark::take(cx), window, cx);
    }

    /// A template can wait for the catalog before revealing a parked choice.
    /// Respect input since the user chose it when the question asks for focus.
    fn check_hook_question_since(
        &mut self,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.checkout_launch_waits() || self.press_waits_for_read() {
            return;
        }
        let tab = self.draft.tab;
        self.hook_offer_on_return[offer_slot(tab)] = None;
        self.hook_question = None;
        let Some(agent) = Self::hook_agent(&self.draft, tab) else {
            return;
        };
        // Picking the same agent again hands the decision back to the live
        // question. Undo must respect a subsequent Cancel or a settled read.
        if let Some(banner) = &mut self.escalation
            && banner.displaced_offers[offer_slot(tab)] == Some(agent)
        {
            banner.displaced_offers[offer_slot(tab)] = None;
        }
        if self.hook_hint_dismissed(agent, cx) {
            return;
        }
        self.hook_pick += 1;
        let pick = self.hook_pick;
        self.hook_question = Some(HookQuestion {
            agent,
            tab,
            pick,
            inline: None,
            failed_run: FailedRunPin::default(),
            press: None,
        });
        let handle = window.window_handle();
        let launcher = cx.weak_entity();
        crate::settings::read_hook_setup(agent, cx, move |reply, cx| {
            let _ = cx.update_window(handle, |_, window, cx| {
                let _ = launcher.update(cx, |launcher, cx| {
                    let Some(state) = launcher
                        .hook_question
                        .as_mut()
                        .filter(|state| state.pick == pick)
                    else {
                        return;
                    };
                    let press = state.press.take();
                    let open = launcher
                        .layer
                        .is_some_and(|layer| crate::layers::is_open(layer, window, cx));
                    if matches!(reply, Ok(false))
                        && !launcher.hook_hint_dismissed(agent, cx)
                        && open
                    {
                        // The question decides about the launch from here on. It opens in answer to the press, if there
                        // was one, so a key or click between the agent and that press does not keep focus from it.
                        let mark = press.map_or(mark, |press| press.mark);
                        let inline = ask(
                            agent,
                            pick,
                            launcher.verb(cx),
                            &launcher.draft.mode,
                            &mark,
                            window,
                            cx,
                        );
                        let source = launcher.source_consent(cx);
                        if let Some(state) = launcher.hook_question.as_mut() {
                            state.inline = Some(inline);
                            // Hold the run now. The source can fail again before the question's first frame.
                            state.pin_failed_run(source);
                        }
                    } else {
                        launcher.hook_question = None;
                        // Closing the launcher took the press back, so nothing is said either.
                        if let Some(press) = press.filter(|_| open) {
                            launcher.launch_after_read(press, window, cx);
                        }
                    }
                    cx.notify();
                });
            });
        });
        cx.notify();
    }

    /// Keep a press of Launch until the setup setting is read, in place of an earlier one, so that at most one session
    /// starts (R-P8CTX). `source` is the permission to stop or replace the source that the press was shown.
    ///
    /// Only a draft that could launch now is kept. A refused one says why at once, like any other press, and takes an
    /// earlier press with it: after "Not launched." nothing may start by itself.
    pub(super) fn press_during_read(
        &mut self,
        source: SourceConsent,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let refused = self.refusal(cx).is_some();
        let press = (!refused).then(|| PressDuringRead {
            draft: Box::new(self.draft.clone()),
            shown: self
                .hook_destination(cx)
                .map(|destination| ShownHookLaunch {
                    source,
                    destination,
                    custom_agents: self.listed_custom_agents(cx),
                }),
            mark,
        });
        if let Some(state) = &mut self.hook_question {
            state.press = press;
            // A retained press can replace the source without another keystroke. Record it here
            // even though an edit can still take it back (R-8E0C9).
            if state.press.is_some() {
                self.record_pending_replacement(cx);
            }
        }
        if refused {
            self.launch(source, mark, window, cx);
        } else {
            self.clear_press_result();
            self.pressed = false;
            cx.notify();
        }
    }

    /// Send the launch that waited for the setup setting, now that there is nothing to ask. The launcher stayed open and
    /// said nothing meanwhile, so a launch that cannot go out has to say why.
    fn launch_after_read(
        &mut self,
        press: PressDuringRead,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The default folder can settle elsewhere during the read. Take that in first, or the launch would start in a
        // folder the launcher no longer shows.
        if self.settle_folder_default(cx) {
            self.sync_fields(window, cx);
        }
        self.refresh_custom_capabilities(cx);
        // Kept as a note, unlike what refuses an ordinary press. That one is worked out anew in every frame, so it would go
        // away by itself when a host reconnects, say, and nothing would tell the user that the launch they were waiting
        // for is not coming.
        if let Some(reason) = self.refusal(cx) {
            let host_lost = self.draft.target.is_none()
                && self.chosen_host(cx).is_some_and(|host| {
                    !matches!(host.state, HostStateView::Connected { .. })
                        && !self.draft.can_wake(host)
                });
            if host_lost {
                // Launch's own words ask for a connected host, which would be untrue once this one is back.
                self.wake_refused(
                    HostSentence::new("launcher-hook-launch-blocked")
                        .text(crate::launcher::launch::HOST_LOST),
                    cx,
                );
            } else {
                self.wake_refused(reason, cx);
            }
            return;
        }
        match self.answered_launch(press.shown, cx) {
            Ok(source) => self.launch(source, press.mark, window, cx),
            Err(stale) => self.launch_dropped(Note::StaleAnswer(stale), cx),
        }
    }

    /// Forget a press kept until the setup setting is read, for a caller that says why itself
    /// ([`Launcher::drop_waiting_launch`]).
    pub(super) fn drop_press_during_read(&mut self) {
        if let Some(state) = &mut self.hook_question {
            state.press = None;
        }
    }

    /// The user's edit takes back a launch still waiting for the setup setting: it would start something else than was
    /// pressed. The launcher says so on the plain line it uses for a launch waiting for its checkout folder
    /// ([`Launcher::cancel_checkout_launch`]), and a press of Launch by the same key takes that line away again.
    pub(super) fn cancel_press_during_read(&mut self) {
        if self
            .hook_question
            .as_mut()
            .is_some_and(|state| state.press.take().is_some())
        {
            self.launch_canceled = true;
        }
    }

    /// [`Launcher::cancel_press_during_read`], for a press that may have changed nothing: only if the draft differs from
    /// the one Launch was pressed on.
    pub(super) fn cancel_changed_press(&mut self) {
        if self
            .hook_question
            .as_ref()
            .and_then(|state| state.press.as_ref())
            .is_some_and(|press| !press.draft.same_choices(&self.draft))
        {
            self.cancel_press_during_read();
        }
    }

    /// A pending read counts as unanswered. Cancel closes the inline question. A save
    /// leaves it open, but the user has already answered it.
    fn unanswered_hook_offer(&self, cx: &App) -> Option<(Tab, HookAgent)> {
        let question = self.hook_question.as_ref()?;
        (self.hook_setting_unread()
            || self
                .hook_inline(cx)
                .is_some_and(|inline| !inline.in_flight(cx)))
        .then_some((question.tab, question.agent))
    }

    /// Keep a question with its original tab and agent. A tab change can preserve an unanswered offer, including
    /// when search changes tabs. A settled answer must never become a fresh offer through Undo.
    pub(super) fn retire_hook_answer(&mut self, cx: &App) {
        let mut keep_visible = false;
        if let Some((tab, agent)) = self.unanswered_hook_offer(cx) {
            keep_visible =
                tab == self.draft.tab && Some(agent) == Self::hook_agent(&self.draft, tab);
            if !keep_visible {
                self.hook_offer_on_return[offer_slot(tab)] = Some(agent);
            }
        }
        // A batch can replace both choices. Later edits can replace them again
        // while Undo still restores the same original draft. Give Undo only
        // the unanswered offers that can no longer follow their own tab.
        for tab in [Tab::Agent, Tab::Command] {
            let parked = &mut self.hook_offer_on_return[offer_slot(tab)];
            let current = Self::hook_agent(&self.draft, tab);
            if let Some(agent) = parked.take_if(|agent| Some(*agent) != current)
                && let Some(banner) = &mut self.escalation
                && Self::hook_agent(&banner.escalation.undo, tab) == Some(agent)
            {
                banner.displaced_offers[offer_slot(tab)] = Some(agent);
            }
        }
        if !keep_visible {
            self.hook_question = None;
        }
    }

    pub(super) fn hook_inline(&self, cx: &App) -> Option<&Inline<HookAnswer>> {
        self.hook_question
            .as_ref()?
            .inline
            .as_ref()
            .filter(|inline| inline.is_open(cx))
    }

    /// Whether the setup setting is still being read, when nothing has been asked yet. A press of Launch is then kept
    /// ([`Launcher::press_during_read`]). An open question instead ignores Launch, by button and by key alike, since only
    /// its own answers may start the session ([`Launcher::hook_inline`]).
    pub(super) fn hook_setting_unread(&self) -> bool {
        self.hook_question
            .as_ref()
            .is_some_and(|state| state.inline.is_none())
    }

    pub(super) fn hook_write_in_flight(&self, cx: &App) -> bool {
        self.hook_inline(cx)
            .is_some_and(|inline| inline.in_flight(cx))
    }

    /// Edits could take the question away before its error is visible. Only the question's
    /// own Cancel may do that once the write settles. Other questions keep their own policy.
    pub(crate) fn hook_save_holds_form(&self, cx: &App) -> bool {
        self.retired_hook_save
            || self.hook_write_in_flight(cx)
            || self
                .hook_inline(cx)
                .is_some_and(|inline| inline.refusal_unseen(cx))
    }

    /// A template accepted first must finish without a competing preference write.
    /// The one-off answer changes no preference and keeps its ordinary launch checks.
    fn hook_template_hold(&self) -> Option<&'static str> {
        if self.save_panel.is_some() {
            Some("Finish or cancel saving the template first.")
        } else if !self.waiting_batches.is_empty() {
            Some("Wait for the model list to load first.")
        } else {
            None
        }
    }
}

/// Give hook setup the primary slot while keeping initial focus on Cancel. A setting write holds the question
/// open until the helm accepts it, so a refusal leaves the one-off launch available.
fn ask(
    agent: HookAgent,
    pick: u64,
    verb: &str,
    mode: &Mode,
    mark: &Mark,
    window: &mut Window,
    cx: &mut Context<Launcher>,
) -> Inline<HookAnswer> {
    let launcher = cx.weak_entity();
    let enabling = launcher.clone();
    let dismissing = launcher.clone();
    // Picking an agent can bring this question up during Browse. Each answer except
    // Cancel would launch or write a setting without going through the footer.
    let available = |answer: Answer, saves: bool| {
        let owner = launcher.clone();
        answer.disabled_while(move |cx| {
            let owner = owner.upgrade()?;
            let launcher = owner.read(cx);
            if launcher.browse_pending() {
                Some(super::BROWSE_PENDING)
            } else if saves {
                launcher.hook_template_hold()
            } else {
                None
            }
        })
    };
    let saves_preference = |answer| available(answer, true);
    let launch_only = |answer| available(answer, false);
    let (setup_help, without_help) = match mode {
        // Either answer can delete the source without another question (R-A4QZ1).
        Mode::ReplaceWith { .. } => {
            use crate::session_list::stop::cleanup_help;
            (
                cleanup_help(
                    "Turn on automatic conversation tracking for this agent on all hosts, start this session, then delete the old one and its state",
                ),
                cleanup_help(
                    "Start this session, then delete the old one and its state. Farhelm will ask about setup again next time.",
                ),
            )
        }
        // Restart with fixes Field::AgentType (R-2YBBH), so this offer never opens there.
        Mode::New | Mode::Clone { .. } | Mode::RestartWith(_) => (
            HoverHelp::tooltip(
                "Turn on automatic conversation tracking for this agent on all hosts, then launch.",
            ),
            HoverHelp::tooltip("Launch now and ask again next time"),
        ),
    };
    let setup = Answer::new(
        format!("Set up and {}", verb.to_ascii_lowercase()),
        setup_help,
        Tier::Primary,
    );
    let dismiss = Answer::new(
        "Don't ask again",
        HoverHelp::tooltip(
            "Dismiss this prompt and the session hint. You can show them again in Settings.",
        ),
        Tier::Neutral,
    );
    let without = Answer::new(format!("{verb} without"), without_help, Tier::Neutral);
    let question = Question::new(
        format!("Set up conversation tracking for {}?", agent.name()),
        saves_preference(setup),
        HookAnswer {
            agent,
            warning: None,
            shown_launch: None,
        },
    )
    .summary(HostSentence::new("hook-setup-consent").text(agent.consent()))
    .fallible_alternative(
        saves_preference(dismiss),
        move |answer, attempt, window, cx| {
            save(answer, attempt, pick, &dismissing, false, window, cx)
        },
    )
    .alternative(launch_only(without), move |answer, window, cx| {
        continue_launch(
            &launcher,
            pick,
            answer.shown_launch,
            false,
            Mark::take(cx),
            window,
            cx,
        );
    })
    .starts_on_cancel();
    prompt::ask_inline_fallible(
        question,
        mark,
        move |answer, attempt, window, cx| save(answer, attempt, pick, &enabling, true, window, cx),
        window,
        cx,
    )
}

/// Spend only the launch shown with this answer. A history read or a new selected session can settle the default
/// before the next frame, so compare after settling it. A one-off answer runs inside the question's own update and
/// a save settles later. In both cases identify the question by its pick without reading the inline prompt itself.
///
/// The question is gone by the time an answer gets here, so an answer that launches nothing has to say why, or it looks
/// ignored (R-5BEXS). A press that waited for the read does not come here: it has no question and no save to report
/// ([`Launcher::launch_after_read`]). What Launch itself refuses shows as it does for any press; anything else is a line
/// of its own. A confirmed save is always said, with the cause unless that is a changed setup, which the saved line
/// covers.
fn continue_launch(
    launcher: &WeakEntity<Launcher>,
    pick: u64,
    shown_launch: Option<ShownHookLaunch>,
    setting_saved: bool,
    mark: Mark,
    window: &mut Window,
    cx: &mut App,
) {
    let _ = launcher.update(cx, |launcher, cx| {
        if !launcher
            .layer
            .is_some_and(|layer| crate::layers::is_open(layer, window, cx))
        {
            return;
        }
        let same_question = launcher
            .hook_question
            .as_ref()
            .is_some_and(|state| state.pick == pick);
        if !same_question {
            // A replaced question cannot authorize a launch, but the setting still saved.
            if setting_saved {
                launcher.hook_setup_saved = Some(true);
                cx.notify();
            }
            return;
        }
        launcher.hook_question = None;
        // The answer asks for a launch, like a press of Launch, so an earlier launch that an edit ended is old news.
        launcher.launch_canceled = false;
        if launcher.settle_folder_default(cx) {
            launcher.sync_fields(window, cx);
        }
        launcher.refresh_custom_capabilities(cx);
        if launcher.template_drop_unread() {
            // A saved answer cannot reach this check with an unread notice today. The
            // question waits for the notice and a save prevents new picks. Keep the
            // backstop for both launch answers (R-5BEXS) so a launch refusal can never
            // replace the notice or hide the outcome of a successful save.
            if setting_saved {
                launcher.hook_setup_saved = Some(false);
            }
        } else if launcher.refusal(cx).is_some() {
            if setting_saved {
                launcher.hook_setup_saved = Some(shown_launch.is_some());
            } else {
                // The one-off answer presses the main action, so any refusal shows beside that action.
                // An older note would stand beside that reason or hide it.
                launcher.note = None;
                launcher.pressed = true;
            }
        } else {
            match launcher.answered_launch(shown_launch, cx) {
                // The helm checks this guard against the source it finds. A newer warning cannot widen the answer.
                Ok(source) => launcher.launch(source, mark, window, cx),
                Err(StaleAnswer::Setup) if setting_saved => {
                    launcher.hook_setup_saved = Some(true);
                }
                Err(stale) => {
                    if setting_saved {
                        launcher.hook_setup_saved = Some(false);
                    }
                    launcher.launch_dropped(Note::StaleAnswer(stale), cx);
                }
            }
        }
        cx.notify();
    });
}

/// Use the settings operation key for both writes. A refusal leaves the one-off answer available, and success
/// launches only for the enabling answer and only while the same question still owns the draft.
fn save(
    answer: HookAnswer,
    attempt: Attempt,
    pick: u64,
    launcher: &WeakEntity<Launcher>,
    enable: bool,
    window: &mut Window,
    cx: &mut App,
) {
    // The prompt has accepted the answer and is still borrowed here. Freeze the countdown
    // and text inputs directly before even a synchronous failure can race the next frame.
    let _ = launcher.update(cx, |launcher, cx| {
        launcher.stop_escalation_count(cx);
        // Escape must not discard a pending model while the question owns the draft.
        launcher.hide_model_list(window, cx);
        launcher.hold_setup_inputs(true, cx);
        cx.notify();
    });
    let command = if enable {
        crate::settings::hook_setup_command(answer.agent, true)
    } else {
        crate::settings::dismiss_hook_setup_command(answer.agent)
    };
    let (Some(operations), Ok(command)) = (session::current_operations(cx), command) else {
        attempt.failed("Couldn't save the setting.", cx);
        return;
    };
    let mark = Mark::take(cx);
    let handle = window.window_handle();
    let pending = Rc::new(Cell::new(Some(attempt)));
    let settling = pending.clone();
    let continuing = launcher.clone();
    // Neither "Don't ask again" nor enabling setup beside an unavailable launch authorizes a
    // replacement. A launch shown with "Set up and replace" does, once the write starts (R-8E0C9).
    let launches = enable && answer.shown_launch.is_some();
    let started = operations.update(cx, |operations, cx| {
        operations.start(&OpKey::preferences(), command, cx, move |settled, cx| {
            let Some(attempt) = settling.take() else {
                return;
            };
            match &settled.outcome {
                Outcome::Refused(refusal) => attempt.failed(
                    HostSentence::new("hook-setup-save-error")
                        .text("Could not save the setting. ")
                        .host(&refusal.words),
                    cx,
                ),
                Outcome::Done(_) | Outcome::Accepted(_) => {
                    attempt.succeeded(cx);
                    if enable {
                        let _ = cx.update_window(handle, |_, window, cx| {
                            continue_launch(
                                &continuing,
                                pick,
                                answer.shown_launch,
                                true,
                                mark,
                                window,
                                cx,
                            );
                        });
                    }
                }
            }
            let _ = continuing.update(cx, |launcher, cx| {
                // If the source was replaced there is no prompt left to report
                // a failed write. Success above still records the saved setting.
                if std::mem::take(&mut launcher.retired_hook_save)
                    && let Outcome::Refused(refusal) = &settled.outcome
                {
                    launcher.wake_refused(
                        HostSentence::new("hook-setup-save-error")
                            .text("Could not save the setting. ")
                            .host(&refusal.words),
                        cx,
                    );
                }
                cx.notify();
            });
        })
    });
    if let Err(error) = &started
        && let Some(attempt) = pending.take()
    {
        attempt.failed(
            match error {
                crate::operations::NotStarted::Busy(_) => {
                    format!("Not saved: {}", crate::operations::NotStarted::BUSY_REASON)
                }
                _ => "Couldn't save the setting.".to_owned(),
            },
            cx,
        );
    }
    let _ = launcher.update(cx, |launcher, cx| {
        if started.is_ok() && launches {
            launcher.record_pending_replacement(cx);
        }
        cx.notify();
    });
}
