//! The launcher's view of one saved custom agent choice. A failed refresh can't establish deletion,
//! but the helm can still report it when it handles Restart with….

use farhelm_helm_client::collections::Collections;
use farhelm_proto::custom_agents::CustomAgent;
use farhelm_proto::ui_channel::{Availability, Collection};

use super::draft::{LaunchDraft, Tab};
use crate::host_text::{HostSentence, HostText, Line};
use crate::settings::Link;

/// The Agent tab lets you switch agents. Restart with keeps the ID fixed and needs different advice.
pub(super) const DELETED_AGENT_HELP: &str =
    "This custom agent was deleted. Choose another agent to launch.";

/// An absent registration cannot supply a launch yet. A retained entry still supplies its real capabilities while
/// a refresh fails. Reporting and resumption are independent capabilities of an entry that can be used.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum CustomRegistration {
    Present {
        supports_resumption: bool,
        supports_reporting: bool,
    },
    #[default]
    Loading,
    Unavailable(HostText),
    Deleted,
}

impl LaunchDraft {
    /// Restart with keeps both choices fixed even if a session update arrives before the reply.
    pub(super) fn restart_custom_id(&self) -> Option<&str> {
        match self.tab {
            Tab::Agent => self.agent.custom_agent.as_deref(),
            Tab::Command => self.command.custom_agent.as_deref(),
        }
    }
}

/// The session row and header append the ID separately. Leave the recovery steps to the launcher.
pub(super) fn deleted_outcome(tab: Tab) -> &'static str {
    match tab {
        Tab::Agent => {
            "Custom agent deleted. Restart with… requires \"Supports session resumption\" for ID"
        }
        Tab::Command => "Custom agent deleted. Restart with… requires ID",
    }
}

/// Name the registration on both tabs. Mention the switch only for Agent launches (R-H4WEE, R-XR5J9).
pub(super) fn deleted_refusal(id: &str, element_id: &'static str, tab: Tab) -> HostSentence {
    let reason = HostSentence::new(element_id)
        .text("The custom agent with ID ")
        .mono(&HostText::from_host(id));
    // A stored launch can outlive the right to register its ID (R-8TTK1). Changing the ID in Add
    // wouldn't repair this launch, so don't promise that saving the form will get it going again.
    if farhelm_proto::custom_agents::validate_id(id).is_err() {
        let reason = reason.text(" was deleted. Farhelm can't register this ID again.");
        let reason = match tab {
            Tab::Agent => reason.text(
                " Restart with… needs this agent with \"Supports session resumption\" turned on.",
            ),
            Tab::Command => reason,
        };
        return reason
            .text(" If Restart is available, you can still restart without changing settings.");
    }
    reason.text(match tab {
        Tab::Agent => " was deleted. To use Restart with…, register it again in Settings and turn on \"Supports session resumption\".",
        Tab::Command => " was deleted. To use Restart with…, register it again in Settings.",
    })
}

impl CustomRegistration {
    pub(super) fn of(agent: &CustomAgent) -> Self {
        Self::Present {
            supports_resumption: agent.supports_resumption,
            supports_reporting: agent.supports_reporting,
        }
    }

    /// Consult the retained entries before the result of the latest read. The collection already owns retention.
    pub(super) fn read(collections: &Collections, id: &str) -> Self {
        if let Some(agent) = collections.get::<CustomAgent>(id) {
            return Self::of(agent);
        }
        match collections
            .meta(Collection::CustomAgents)
            .map(|meta| &meta.availability)
        {
            None => Self::Loading,
            Some(Availability::Unavailable { error }) => {
                Self::Unavailable(HostText::from_host(error.as_str()))
            }
            Some(Availability::Available) => Self::Deleted,
        }
    }

    /// A read in progress or a failed read leaves the entry's capabilities unknown.
    pub(super) fn is_unread(&self) -> bool {
        matches!(self, Self::Loading | Self::Unavailable(_))
    }

    /// Common launch wording. Deletion has different recovery actions on the Agent and Command tabs.
    pub(super) fn refusal(&self, deleted: &'static str) -> Option<&'static str> {
        match self {
            Self::Present { .. } => None,
            Self::Loading => Some("Loading custom agents…"),
            Self::Unavailable(_) => Some("Couldn't load custom agents"),
            Self::Deleted => Some(deleted),
        }
    }

    /// Restart with recompiles its launch using the current entry. The saved resume command permits opening the
    /// editor while the current entry is unknown, but launching still waits for a usable registration.
    ///
    /// The menu, More options and the refusal alert each supply their own element ID. Keep unread reasons as app
    /// lines so the footer recognizes when the catalog status already says the same thing.
    pub(super) fn restart_refusal(&self, id: &str, element_id: &'static str) -> Option<Line> {
        match self {
            Self::Present {
                supports_resumption: false,
                ..
            } => Some(
                "This custom agent no longer supports resuming conversations. Turn on \"Supports session resumption\" in Settings to restart it.".into(),
            ),
            Self::Deleted => Some(deleted_refusal(id, element_id, Tab::Agent).into()),
            _ => self.refusal("").map(Line::from),
        }
    }

    /// An unread list alone offers no fix (R-9BKQW). The launcher can also pass `Deleted` on the
    /// strength of the helm's reply (R-Y7NHS). An ID that can't be registered again has no fix in Settings,
    /// and [`deleted_refusal`] says so.
    pub(super) fn restart_fix(&self, id: &str) -> Option<Link> {
        match self {
            Self::Present {
                supports_resumption: false,
                ..
            } => Some(Link::CustomAgentResumption(id.to_owned())),
            Self::Deleted => farhelm_proto::custom_agents::validate_id(id)
                .is_ok()
                .then(|| Link::AddCustomAgent(id.to_owned())),
            Self::Present { .. } | Self::Loading | Self::Unavailable(_) => None,
        }
    }
}
