//! The launcher's permission banner and outline (R-2456G, R-V6FWR), ported from the old
//! `.permission-escalation-banner` at reference commit `24bc0580`.
//!
//! Hand edits and template batches supply the comparison and the draft Undo needs. Keep
//! that snapshot separate from the note beside the agent controls. A later edit can change
//! the note while the banner still offers to restore the whole draft.
//!
//! The generation identifies both transitions and guards clicks and the ticker's deadline. Hover,
//! focus and a Restart setup save pause the deadline. Window inactivity doesn't (R-2HHWP).

use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Context, FocusHandle, FontWeight, HoverListenerMode, InteractiveElement as _,
    IntoElement, ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, accesskit::Live, div, px,
};

use super::{Launcher, on_launcher, search::SetupSource};
use crate::components::{Button, HoverHelp, Role, Tier, outline_fade, slide_down};
use crate::focus::{self, Mark};
use crate::hook_setup::HookAgent;
use crate::host_text::HostSentence;
use crate::launcher::draft::{Edit, Escalation, LaunchDraft};
use crate::theme::{self, metrics};
use crate::ticker;

/// Time the banner can spend unheld, the old `permission-banner-lifetime 8s`.
const SHOWS_FOR: Duration = Duration::from_secs(8);

/// The width of the permission control's red outline, and of the banner's bottom edge: the old `outline: 4px solid` and
/// `border-bottom: 3px solid`.
const OUTLINE: f32 = 4.;
const EDGE: f32 = 3.;

/// The banner while it shows. One at most; a new one replaces it.
pub(super) struct EscalationBanner {
    /// Identifies the banner drawn for this frame. The transitions use it to
    /// start afresh and the buttons use it to ignore clicks after replacement.
    generation: u64,
    pub(super) escalation: Escalation,
    /// Undo puts this note back with the draft, even if the batch cleared it.
    notice_before: Option<String>,
    /// Only offers displaced while Undo is available. A later Command edit can
    /// displace an offer or bring it back for the user to answer.
    pub(super) displaced_offers: [Option<HookAgent>; 2],
    /// The source that filled the draft Undo restores. A template can change both the agent and the source at once.
    source_before: Option<SetupSource>,
    /// Undo restores the alternatives visible alongside the marked setup.
    pin_before: Option<super::recents::PinnedRecentFilter>,
    /// The time left to show, as of the last time the count stopped or started.
    remaining: Duration,
    /// While counting: when the count last started, and the deadline that takes the banner away when it runs out.
    /// `None` while the banner is held.
    counting: Option<(Instant, ticker::Deadline)>,
    /// Whether the pointer is over the banner, as its hover listener last said.
    hovered: bool,
    undo_focus: FocusHandle,
    dismiss_focus: FocusHandle,
}

impl Launcher {
    /// A switch retires the previous banner. A reset alone replaces it only on escalation.
    /// Call after editing the draft but before retiring setup offers or replacing the source mark.
    pub(super) fn follow_escalation(
        &mut self,
        switched_agent: bool,
        escalation: Option<Escalation>,
        notice_before: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if switched_agent {
            self.escalation = None;
        }
        let Some(escalation) = escalation else {
            return;
        };
        self.escalation_generation += 1;
        self.escalation = Some(EscalationBanner {
            generation: self.escalation_generation,
            displaced_offers: [None; 2],
            escalation,
            notice_before,
            source_before: self.search_box.source.clone(),
            pin_before: self.recent_pin.clone(),
            remaining: SHOWS_FOR,
            counting: None,
            hovered: false,
            undo_focus: cx.focus_handle().tab_stop(true),
            dismiss_focus: cx.focus_handle().tab_stop(true),
        });
        self.start_escalation_count(cx);
        cx.notify();
    }

    /// [`Self::follow_escalation`] for a hand edit's result, before its notice replaces the one shown.
    pub(super) fn follow_edit_escalation(&mut self, edit: &Edit, cx: &mut Context<Self>) {
        self.follow_escalation(
            edit.switched_agent,
            edit.escalation.clone(),
            self.notice.clone(),
            cx,
        );
    }

    /// Start counting the banner's remaining time down, if it is not counting already.
    fn start_escalation_count(&mut self, cx: &mut Context<Self>) {
        let launcher = cx.weak_entity();
        let now = cx.background_executor().now();
        let Some(banner) = &mut self.escalation else {
            return;
        };
        if banner.counting.is_some() {
            return;
        }
        let generation = banner.generation;
        let deadline = ticker::after(banner.remaining, cx, move |cx| {
            let _ = launcher.update(cx, |launcher, cx| {
                if launcher.take_escalation(generation).is_some() {
                    cx.notify();
                }
            });
        });
        banner.counting = Some((now, deadline));
    }

    /// Drop the deadline and keep the time left. A Restart setup answer must do this
    /// when it starts the save, since the deadline can fire before the next draw.
    pub(super) fn stop_escalation_count(&mut self, cx: &App) {
        let now = cx.background_executor().now();
        if let Some(banner) = &mut self.escalation
            && let Some((started, _deadline)) = banner.counting.take()
        {
            banner.remaining = banner
                .remaining
                .saturating_sub(now.saturating_duration_since(started));
        }
    }

    /// Resume only once the last hold ends. The save holds through presentation of a refusal,
    /// and focus can move without telling the launcher, so recheck on each draw.
    fn follow_escalation_hold(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(banner) = &self.escalation else {
            return;
        };
        let held = self.hook_save_holds_form(cx)
            || banner.hovered
            || banner.undo_focus.is_focused(window)
            || banner.dismiss_focus.is_focused(window);
        match (held, banner.counting.is_some()) {
            (true, true) => self.stop_escalation_count(cx),
            (false, false) => self.start_escalation_count(cx),
            _ => {}
        }
    }

    /// A template shortcut can replace the banner before the previous frame's
    /// buttons stop taking clicks. Only retire the banner that owned the callback (R-188T6).
    fn take_escalation(&mut self, generation: u64) -> Option<EscalationBanner> {
        self.escalation
            .take_if(|banner| banner.generation == generation)
    }

    /// Restore the earlier draft and return to search. Undo would replace a confirmed launch
    /// during a save and could take a Restart setup refusal away before the user saw it.
    fn undo_escalation(&mut self, generation: u64, window: &mut Window, cx: &mut Context<Self>) {
        if self.answer_saving(cx) {
            return;
        }
        let Some(banner) = self.take_escalation(generation) else {
            return;
        };
        let mark = Mark::take(cx);
        // Behind a new environment `~` shows either way, and the host's folder is the one set aside.
        let folders = |draft: &LaunchDraft| (draft.folder.clone(), draft.folder_aside.clone());
        let before = folders(&self.draft);
        // A pending listing belongs to the discarded draft even if the folder stays the same.
        self.browse.forget_pending();
        // Undo can reveal a different launch even when it lowers permissions.
        if self.draft.tab != banner.escalation.undo.tab {
            self.launch_revision += 1;
        }
        // Undo restores choices. It cannot restore an agent that another client replaced.
        let source_agent = self.draft.source_agent.take();
        self.draft = *banner.escalation.undo;
        self.draft.source_agent = source_agent;
        self.invalidate_preview_after_undo();
        if folders(&self.draft) != before {
            self.drop_folder_highlight();
            self.folder_picked();
        }
        self.notice = banner.notice_before;
        self.search_box.source = banner.source_before;
        self.recent_pin = banner.pin_before;
        // The whole draft goes back, whatever was edited since, so text typed for the later one goes too.
        self.drop_typed_model(window, cx);
        self.sync_fields(window, cx);
        self.changed(cx);
        // changed() may just have parked the other tab's unanswered offer.
        // Merge the displaced choices into those slots so both can come back.
        for (parked, restored) in self
            .hook_offer_on_return
            .iter_mut()
            .zip(banner.displaced_offers)
        {
            if restored.is_some() {
                *parked = restored;
            }
        }
        self.recheck_hook_on_return(mark, window, cx);
        focus::focus_in_layer(&self.search.focus_handle(cx), &mark, window, cx);
    }

    /// Dismiss keeps the new settings and puts focus back in the search box.
    fn dismiss_escalation(&mut self, generation: u64, window: &mut Window, cx: &mut Context<Self>) {
        if self.take_escalation(generation).is_none() {
            return;
        }
        let mark = Mark::take(cx);
        focus::focus_in_layer(&self.search.focus_handle(cx), &mark, window, cx);
        cx.notify();
    }

    /// Show the permission warning with Undo and Dismiss at the top of the dialog.
    /// `holding` keeps Undo unavailable during a YOLO or Restart setup save.
    /// Only Restart setup also holds Dismiss and pauses the countdown.
    ///
    /// The message interrupts a screen reader (R-2456G), since Undo is offered for a few seconds only. The band's alert
    /// role announces nothing by itself.
    pub(super) fn escalation_band(
        &mut self,
        holding: bool,
        palette: &theme::Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.follow_escalation_hold(window, cx);
        let banner = self.escalation.as_ref()?;
        let setup_held = self.hook_save_holds_form(cx);
        // Undo restores a snapshot, including the writing that predates the switch.
        // Protect later edits even when they have nothing to do with permissions.
        let saved = &banner.escalation.undo;
        let draft = &self.draft;
        let drops_edits = self.has_model_input()
            || (self.discards_writing(cx)
                && (draft.prompt != saved.prompt
                    || draft.conversation != saved.conversation
                    || draft.command != saved.command
                    || draft.name != saved.name
                    || draft.folder != saved.folder
                    || draft.folder_aside != saved.folder_aside
                    || draft.checkout != saved.checkout
                    || draft.agent.wrapper != saved.agent.wrapper
                    || draft.agent.permission_flags != saved.agent.permission_flags
                    || draft.agent.custom_effort != saved.agent.custom_effort
                    || draft.agent.model != saved.agent.model));
        let message = HostSentence::new("launcher-escalation-words")
            .text(banner.escalation.message())
            .announced(Live::Assertive);
        let generation = banner.generation;
        let hover = cx.weak_entity();
        let band = div()
            // A new banner is a new element, the words inside it included, so assistive technology announces it afresh
            // even where it replaces one in place (under reduced motion nothing else marks the change).
            .id(SharedString::from(format!(
                "launcher-escalation-{generation}"
            )))
            .debug_selector(|| "launcher-escalation".into())
            .role(Role::Alert)
            .aria_label(message.accessible_name())
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .p(px(12.))
            .border_b(px(EDGE))
            .border_color(theme::color(palette.danger))
            .bg(theme::color(palette.danger_tint))
            .text_size(metrics::TEXT_MD)
            .text_color(theme::color(palette.fg_0))
            // Hover is followed whatever the last input was: by default GPUI takes a key press for the pointer leaving,
            // which would let the banner run out under a resting pointer while the user types in the search box.
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(move |over, _, cx| {
                let over = *over;
                let _ = hover.update(cx, |launcher, cx| {
                    if let Some(banner) = &mut launcher.escalation
                        && banner.hovered != over
                    {
                        banner.hovered = over;
                        cx.notify();
                    }
                });
            })
            .child(
                div()
                    .flex_none()
                    .self_start()
                    .text_color(theme::color(palette.danger))
                    .child("⚠"),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(240.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(message),
            )
            .child(
                Button::new(
                    "launcher-escalation-undo",
                    "Undo",
                    HoverHelp::tooltip(banner.escalation.undo_help()),
                    Role::Button,
                )
                .tier(Tier::Neutral)
                .focus(&banner.undo_focus)
                .discards(!holding && drops_edits)
                .busy(holding)
                .on_click(on_launcher(
                    cx.weak_entity(),
                    move |launcher, window, cx| launcher.undo_escalation(generation, window, cx),
                )),
            )
            .child(
                Button::new(
                    "launcher-escalation-dismiss",
                    "Dismiss",
                    HoverHelp::tooltip("Dismiss this permission warning"),
                    Role::Button,
                )
                .tier(Tier::Neutral)
                .focus(&banner.dismiss_focus)
                .busy(setup_held)
                .on_click(on_launcher(
                    cx.weak_entity(),
                    move |launcher, window, cx| launcher.dismiss_escalation(generation, window, cx),
                )),
            );
        Some(slide_down(
            SharedString::from(format!("launcher-escalation-slide-{generation}")),
            band,
        ))
    }

    /// `control`, the permission control, with the banner's thick red outline around it while a banner shows: fading
    /// from the banner's start, or static under reduced motion (the transition's own rule). The outline is drawn
    /// outside the control's edge, as the old `outline-offset: 0` drew it, in room that the wrapper always keeps, so
    /// the control does not move when it comes or goes.
    ///
    /// NOTE: The outline is a box of its own beside the control and never holds it. The fade needs an id that changes
    /// with each banner, and an id around the control is part of the control's identity: every option would lose
    /// keyboard focus when a banner came or went (R-ESBSE).
    pub(super) fn with_escalation_outline(
        &self,
        control: impl IntoElement,
        palette: &theme::Palette,
        cx: &App,
    ) -> impl IntoElement {
        let danger = theme::color(palette.danger);
        let outline = self.escalation.as_ref().map(|banner| {
            outline_fade(
                SharedString::from(format!("launcher-escalation-outline-{}", banner.generation)),
                div()
                    .absolute()
                    .inset_0()
                    .border(px(OUTLINE))
                    .border_color(danger)
                    // Tests find the outline by where it is drawn; it is drawn only while a banner shows.
                    .debug_selector(|| "launcher-escalation-outline".into()),
                danger,
                cx,
            )
        });
        div()
            .relative()
            .p(px(OUTLINE))
            .m(px(-OUTLINE))
            .child(control)
            .children(outline)
    }
}
