//! The launcher's "Create a sandbox for this session?": the inline question it asks before sending a create that would
//! make a billed environment, and the consent its "Create and launch" gives that create.
//!
//! R-1FQYB and R-H5QV0 (the question, its words, the setting that skips it) and R-4PAGG (a question with a risky answer
//! starts on its harmless one). Ported from the old launcher's sandbox question in `list/create_form.rs` at reference
//! commit `24bc0580`, drawn by the prompt foundation's inline question in the launcher's notices region, where the YOLO
//! question goes (`yolo_question` is the pattern). Here's the TLDR:
//!
//! - **When.** A press of Launch (or anything that submits the draft) whose request is a new environment the provider
//!   asks about ([`crate::environment_ui::ProviderUi::creation_question`]) asks first and sends nothing. The provider
//!   decides. Both the opening account read and the session proposal must allow a skip.
//!   Send a skip unconfirmed (R-H5QV0). A container never asks.
//! - **Out of sight.** A quick launch prepared out of sight (`prepare_unseen`) reaches the same press without the
//!   launcher on screen, and its launcher comes back to show the question rather than create anything, as the old app
//!   revealed its hidden quick launch to ask. The question is asked when the launcher is next shown, under the same
//!   moved-on rule as a refusal (behind the notice if the user moved on).
//! - **The answers.** Cancel ("create no sandbox and keep the launcher open") sends nothing and leaves the launcher and
//!   its draft as they were. "Create and launch" submits the same draft once more, with consent, which sends exactly
//!   one create with `confirmed` set and the scope shown in the question. Focus starts on Cancel, the harmless answer
//!   required by R-4PAGG. A "Tensorlake pricing" link sits between the words and the answers
//!   ([`crate::prompt::Question::link`]).
//! - **Consent is for one create.** Create and launch's consent is an argument of the one submit it makes; any later
//!   submit asks again, a press after the helm refused that create included, as the old launcher's did.
//! - **Only the first billed create can skip.** Reusing the opening account read after a refused skip can
//!   repeat the same refusal at every press. Reusing it after a refused answer can silently skip a question
//!   about a different size if a refreshed proposal allows skipping again (R-NHF77).
//! - **Retired by an edit.** Any edit of the draft takes the question away (`Launcher::changed`), as it does the YOLO
//!   question's: it asked about the draft as it was.

use farhelm_proto::environment::{CreationOwnership, CreationScope};
use farhelm_proto::recipes::RecipeView;
use farhelm_proto::ui_channel::{Availability, Collection};
use farhelm_proto::{RecipePlaceView, session_requests::EnvironmentCreateBody};
use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Window, div,
};

use super::Launcher;
use crate::components::{HoverHelp, Tier};
use crate::environment_ui::{CreationQuestion, ProviderUi};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::launcher::request::Refusal;
use crate::prompt::{self, Answer, Inline, Question};
use crate::settings::Link;

/// Freeze the scope and wording together. A quick launch can wait out of sight
/// through catalog updates before its inline question first appears.
pub(in crate::launcher) struct SandboxState {
    ask: CreationQuestion,
    inline: Option<Inline<CreationScope>>,
}

impl Launcher {
    /// Hold a billed create if the provider's proposal is missing, unavailable or needs confirmation.
    /// A held submit sends nothing. The Create and launch answer carries `confirmed_scope`
    /// for this submit, so the outgoing body records exactly what the user saw. Either kind of billed
    /// submission spends the opening skip ([`Launcher::sandbox_skip_spent`]). A held submit leaves it alone.
    ///
    /// The catalog and places arrive separately. Never infer a skip from a missing or stale proposal.
    /// Keep the answer unchanged for admission (R-G1BPM).
    pub(in crate::launcher) fn hold_for_creation_question(
        &mut self,
        body: &mut EnvironmentCreateBody,
        confirmed_scope: Option<CreationScope>,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if let Some(scope) = confirmed_scope {
            self.sandbox_skip_spent = true;
            body.confirmed = true;
            body.confirmed_size = scope.size;
            body.confirmed_scope = Some(scope);
            return false;
        }
        let provider = body.place.provider();
        if !provider.asks_before_creating() {
            return false;
        }
        let collections = self.store.read(cx).collections();
        let key = RecipePlaceView::key(&body.recipe, body.place);
        let proposal = collections
            .get::<RecipePlaceView>(&key)
            .and_then(|row| row.proposal(CreationOwnership::Session));
        let size = collections
            .get::<RecipeView>(&body.recipe)
            .and_then(RecipeView::applicable_size);
        let expected =
            CreationScope::new(&body.recipe, body.place, CreationOwnership::Session, size);
        // A recipe edit can arrive before its proposal. A fresh press can use
        // the new terms once both arrive, without editing the recipe again.
        let available = match collections
            .meta(Collection::RecipePlaces)
            .map(|meta| &meta.availability)
        {
            Some(Availability::Available) => true,
            None => false,
            // A failed refresh keeps the old offers in the store. Even a matching
            // offer with skip enabled cannot stand in for the failed read.
            Some(Availability::Unavailable { error }) => {
                self.wake_refused(
                    HostSentence::new("launcher-proposal-read-failed")
                        .text("Couldn't load recipe setup details: ")
                        .host(&HostText::from_host(error.as_str())),
                    cx,
                );
                return true;
            }
        };
        if !available || size.is_none() || proposal.is_some_and(|offer| offer.scope != expected) {
            self.wake_refused(
                HostSentence::new("launcher-proposal-updating").text(
                    "Recipe setup details are still updating. Press Launch again in a moment.",
                ),
                cx,
            );
            return true;
        }
        let Some(proposal) = proposal else {
            let reason = Refusal::from(
                "Recipe setup details are unavailable. Check the recipe in Settings and try again.",
            );
            self.wake_refused(reason.fixed_at(Link::Recipe(body.recipe.clone())), cx);
            return true;
        };
        if let Some(reason) = &proposal.unavailable_reason {
            self.wake_refused(
                HostSentence::new("launcher-proposal-unavailable")
                    .host(&HostText::from_host(reason.as_str())),
                cx,
            );
            return true;
        }
        let account = self
            .account
            .settings()
            .ok()
            .filter(|_| !self.sandbox_skip_spent);
        let Some(words) = ProviderUi(provider).creation_question(proposal, account) else {
            self.sandbox_skip_spent = true;
            return false;
        };
        self.sandbox = Some(SandboxState {
            ask: words,
            inline: None,
        });
        if self.layer.is_some() {
            self.ask_pending_sandbox(mark, window, cx);
        }
        cx.notify();
        true
    }

    /// Ask the pending creation question, now that the launcher is shown for the user's action at `mark`: right after
    /// the press that needs it, or when a launcher prepared out of sight is brought back. Asked once: a question
    /// already asked stays as it is.
    pub(in crate::launcher) fn ask_pending_sandbox(
        &mut self,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(state) = self.sandbox.as_mut() else {
            return;
        };
        if state.inline.is_some() {
            return;
        }
        let launcher = cx.weak_entity();
        state.inline = Some(prompt::ask_inline(
            question(&state.ask),
            mark,
            move |scope: CreationScope, window, cx| {
                // The answer is the press the launch's moved-on check counts from.
                let mark = Mark::take(cx);
                let _ = launcher.update(cx, |launcher, cx| {
                    launcher.submit(None, Some(scope), Default::default(), mark, window, cx)
                });
            },
            window,
            cx,
        ));
        cx.notify();
    }

    /// The question while it is up, for drawing where the launcher's notices go.
    pub(in crate::launcher) fn sandbox_inline(&self) -> Option<&Inline<CreationScope>> {
        self.sandbox
            .as_ref()
            .and_then(|state| state.inline.as_ref())
    }
}

/// Paging back to the terms can leave focus on a button outside the
/// notices viewport. The first activation then reveals the button. Only
/// a fresh press in view can answer the question (R-G9KB0).
pub(super) fn scrollable_question(inline: &Inline<CreationScope>) -> AnyElement {
    div()
        .capture_key_down(|event, window, cx| {
            if !event.is_held
                && !event.keystroke.modifiers.modified()
                && matches!(event.keystroke.key.as_str(), "enter" | "space")
                && let Some(focused) = window.focused(cx)
                && focus::fully_clipped(&focused, window, cx)
            {
                cx.stop_propagation();
                focus::reveal_control(&focused, window, cx);
            }
        })
        .child(inline.clone())
        .into_any_element()
}

/// The launcher keeps its own answers and starts on Cancel. Only the
/// typed scope travels back with Create and launch. The pricing link and
/// everything it describes come from the same summary as Add host.
fn question(words: &CreationQuestion) -> Question<CreationScope> {
    let summary = &words.summary;
    Question::new(
        words.title,
        Answer::new(
            words.confirm_label,
            HoverHelp::tooltip(words.confirm_help),
            Tier::Primary,
        ),
        words.scope.clone(),
    )
    .line(
        HostSentence::new("sandbox-question-recipe")
            .text("Recipe ")
            .host(&HostText::from_host(summary.recipe.as_str())),
    )
    .line(HostSentence::new("sandbox-question-size").text(summary.size.clone()))
    .line(HostSentence::new("sandbox-question-work").text(summary.work.clone()))
    .line(HostSentence::new("sandbox-question-consequence").text(summary.consequence.clone()))
    .link(
        summary.link_label,
        summary.link_url,
        HoverHelp::tooltip(summary.link_help),
    )
    .cancel_answer(Answer::new(
        "Cancel",
        HoverHelp::tooltip(words.cancel_help),
        Tier::Neutral,
    ))
    .starts_on_cancel()
}
