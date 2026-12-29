//! Links into Settings: a message that names a setting opens the dialog at that control (R-9BKQW).
//!
//! A [`Link`] is data that travels with a message. The code that decides which message to show also decides its link,
//! so nothing ever reads a destination out of the message's words, and rewording a message cannot break its button.
//!
//! This is also the one way in for the workspace-trust hint and the hook hint ([`super::open_at_agent_trust`],
//! [`super::open_at_hook_setup`]). The gear is not a link: it opens Sessions at its first switch ([`super::open`]).

use gpui::{App, FocusHandle, Role, SharedString, Window};

use super::search::Target;
use super::tensorlake_key::Place;
use super::{Choice, Section, TrustAgent, frame, open_dialog};
use crate::components::{Button, HoverHelp, Tier};
use crate::focus::Mark;
use crate::hook_setup::HookAgent;
use crate::hosts::HostQuestion;
use crate::layers::LayerId;

/// A control in Settings that something outside the dialog can send the user to.
///
/// It names the control in the app's own terms and keeps the dialog's page and focus target private to Settings.
/// Opening one changes no setting. When the control is not there (R-9BKQW), the dialog opens on its page all the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Link {
    /// The agent's workspace-trust switch, for the band over a folder-trust question.
    Trust(TrustAgent),
    /// The agent's hook setup switch, for the band about conversation tracking.
    HookSetup(HookAgent),
    /// App's "Show what's new after updates", for a Don't show again the helm refused.
    WhatsNew,
    /// The Hosts switch that turns this question off, for a "don't ask again" that was not saved.
    HostQuestion(HostQuestion),
    /// The API key field on the Tensorlake page.
    TensorlakeKey,
    /// Create SSH key on the Tensorlake page. It is there only while Farhelm has no such key.
    TensorlakeSshKey,
    /// "Supports session resumption" on the page of the registered agent with this ID.
    CustomAgentResumption(String),
    /// Display name on Add custom agent, with the raw ID the session needs to restart.
    AddCustomAgent(String),
    /// The Edit button of the recipe with this name (its name, never its label: R-MGEX3). Edit is where both a sandbox
    /// size and a disk are changed, and a stray press of it bills nothing, unlike Rebuild snapshot beside it.
    Recipe(String),
    /// The whole catalog, including the action to create the first recipe.
    Recipes,
}

impl Link {
    /// The page to show and the control on it to focus.
    fn destination(&self) -> (Section, Target) {
        match self {
            Link::Trust(agent) => (Section::Agent(agent.harness()), Target::Trust(*agent)),
            Link::HookSetup(agent) => (Section::Agent(agent.harness()), Target::HookSetup(*agent)),
            Link::WhatsNew => (Section::App, Target::Choice(Choice::ShowWhatsNew)),
            Link::HostQuestion(question) => (
                Section::Hosts,
                Target::Choice(match question {
                    HostQuestion::Setup => Choice::SkipHostSetupConfirmation,
                    HostQuestion::Remove => Choice::SkipHostRemoveConfirmation,
                }),
            ),
            Link::TensorlakeKey => (
                Section::Tensorlake,
                Target::TensorlakeKey(Place::Tensorlake),
            ),
            Link::TensorlakeSshKey => (Section::Tensorlake, Target::TensorlakeSshKey),
            Link::CustomAgentResumption(id) => (
                Section::CustomAgent(id.clone()),
                Target::CustomAgentResumption,
            ),
            Link::AddCustomAgent(_) => (Section::AddCustomAgent, Target::CustomAgentName),
            // The page itself is told which recipe ([`Self::open`]), since a target is `Copy`.
            Link::Recipe(_) => (Section::Recipes, Target::LinkedRecipe),
            Link::Recipes => (Section::Recipes, Target::Top),
        }
    }

    /// The words on a button that opens this link: where it leads, by the name the Settings sidebar gives it. Custom
    /// agents' pages go by their group's heading, since the sidebar lists each agent under a name of the user's own.
    pub(crate) fn label(&self) -> String {
        let section = self.destination().0;
        let page = match section {
            Section::CustomAgent(_) | Section::AddCustomAgent => frame::Group::of(&section).label(),
            _ => section.label(),
        };
        format!("Open Settings → {page}")
    }

    /// Open Settings on this link's page and put focus on its control: at once when the control can take focus, or as
    /// soon as the page's own read makes it available, unless the user presses something else first (R-8E0C9).
    ///
    /// `opener` and `mark` are as in [`super::open`], and so is the result: the dialog's layer, or `None` when nothing
    /// opened. The caller must be handling the user's press, since a dialog never opens by itself (R-35JH4).
    pub(crate) fn open(
        &self,
        opener: &FocusHandle,
        mark: &Mark,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<LayerId> {
        let (section, target) = self.destination();
        let (layer, dialog) = open_dialog(section, opener, mark, window, cx)?;
        dialog.update(cx, |dialog, cx| {
            if let Link::Recipe(name) = self {
                dialog.link_recipe(name, cx);
            }
            if let Link::AddCustomAgent(id) = self {
                dialog.prefill_add_custom_agent(id, window, cx);
            }
            dialog.focus_or_wait(target, mark, window, cx);
        });
        Some(layer)
    }

    /// A button that opens this link, to put beside the message. `opener` is the focus handle its owner keeps for it:
    /// the button draws with it, and closing Settings returns focus there if the button held it (R-DK175). `help` says
    /// what pressing does. A caller that has more to do once Settings opened makes its own button over [`Self::open`].
    pub(crate) fn button(
        self,
        id: impl Into<SharedString>,
        opener: &FocusHandle,
        help: &'static str,
    ) -> Button {
        let returns_to = opener.clone();
        Button::new(id, self.label(), HoverHelp::tooltip(help), Role::Button)
            .tier(Tier::Neutral)
            .focus(opener)
            .on_click(move |_, window, cx| {
                let mark = Mark::take(cx);
                let _ = self.open(&returns_to, &mark, window, cx);
            })
    }
}
