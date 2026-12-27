//! Helm-GUI API body types that live in the `gui_api` module directory itself.
//!
//! Most of the module's shapes still live in flat files beside `lib.rs` that
//! `gui_api/CONTRACT.md` claims one by one; new shapes go here instead, so the
//! directory's own module owns them without a claim.

pub mod config_bundle;

use crate::session_requests::{CreateSessionBody, RestartSessionBody};
use serde::{Deserialize, Serialize};

/// `POST /api/inspect-resume-goal` previews exactly the create or restart
/// the launcher is about to submit. Replace with uses its nested create.
/// A preview never counts as confirmation, even on a second inspection.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InspectResumeGoalBody<'a> {
    Create {
        request: &'a CreateSessionBody,
    },
    Restart {
        /// The full entry-qualified session ID, as on the restart route.
        session_id: &'a str,
        request: &'a RestartSessionBody,
    },
}

/// The helm adds the destination to the supervisor's observation. Echo it
/// unchanged with the user's answer so a host retarget, removal or adoption
/// cannot redirect consent to another installation with the same thread ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResumeGoalInspection {
    pub host: i64,
    pub incarnation: u64,
    pub entry_uuid: String,
    pub identity: Option<String>,
    pub inspection: crate::ResumeGoalConsent,
}
