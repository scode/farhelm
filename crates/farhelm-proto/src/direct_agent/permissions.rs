//! A live permission setting changes what the agent can do without asking.
//! Its presentation travels with the conversation. Only the authenticated
//! command router accepts a choice. Nothing in DirectAgentInput grants it.
//!
//! The supervisor keeps the native mapping. The action names an exact
//! position in one immutable offer, so equal labels, a reordered catalog
//! or an offer on a replacement attachment cannot redirect consent.

use serde::{Deserialize, Serialize};

use super::{DirectAgentError, check_id, check_label};

/// Limit the whole offer before any display filtering. Dropping just the
/// tail could turn an ambiguous typed name into a unique one.
pub const MAX_PERMISSION_CHOICES: usize = 32;

/// Names and explanations can expand sixfold under JSON escaping. Leave
/// room for the current mode and outstanding questions in every snapshot.
pub const MAX_PERMISSION_OFFER_BYTES: usize = 16 * 1024;

/// The evidence behind the session shield. A pending elevation changes the
/// warning immediately but is never a report of unrestricted execution.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionEvidence {
    #[default]
    Unknown,
    Reported,
    Accepted,
}

/// A recognized restriction is the only positive evidence for a green
/// shield. Unknown modes still have a name and may have a native action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionRisk {
    Restricted,
    Unrestricted,
    #[default]
    Unknown,
}

/// Only the current assessment can improve. Keep the reasons for a run-long
/// warning separate so an accepted change never becomes “YOLO observed”.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionSummary {
    /// Session listings and mutation replies carry the launch generation
    /// even before the first mode report. Restart keeps the session ID and
    /// creation time, and two Restart replies can arrive in reverse order.
    /// Older cache rows and live offers omit this. Only the offer binding
    /// can authorize a change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listed_generation: Option<i64>,
    pub risk: PermissionRisk,
    pub source: PermissionEvidence,
    pub observed_unrestricted: bool,
    pub accepted_unrestricted: bool,
    pub possible_bypass: bool,
    pub pending_elevation: bool,
    /// A persistent Skip permissions flag that native choices cannot
    /// undo. Antigravity can report it. A Codex launch policy alone
    /// grants no such evidence and leaves this false.
    pub launch_bypass: bool,
}

impl PermissionSummary {
    /// Launch bypasses survive a native mode change. The caller also
    /// withholds green for a stale listing, even if the last read was safe.
    pub fn guarded(self, unsafe_launch: bool) -> bool {
        !unsafe_launch
            && !self.launch_bypass
            && self.source != PermissionEvidence::Unknown
            && self.risk == PermissionRisk::Restricted
            && !self.observed_unrestricted
            && !self.accepted_unrestricted
            && !self.possible_bypass
            && !self.pending_elevation
    }
}

/// What the user is authorizing, including when the choice takes effect.
/// A staged choice is lost on detach until dispatched with a new turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionScope {
    Immediately,
    NextTurn,
}

/// Only the adapter knows what a native ID does. Missing documentation
/// leaves the explanation absent and the risk unknown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionChoice {
    pub id: String,
    pub name: String,
    pub explanation: Option<String>,
    pub risk: PermissionRisk,
}

/// An attachment gets a fresh identity even when it reopens the same
/// conversation. Each change to eligibility consumes the old revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PermissionBinding {
    pub viewer: [u8; 16],
    pub run: [u8; 16],
    pub conversation: u64,
    pub revision: u64,
}

/// A command names one exact offer. The helm must compare it with a
/// fresh read on the same connection the write will use. The supervisor
/// repeats that comparison under the lock admitting prompts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PermissionChange {
    pub request: [u8; 16],
    pub binding: PermissionBinding,
    pub target: PermissionTarget,
}

/// Restoring launch settings on clear needs its own disclosure. It never
/// doubles as permission to switch modes on a continuing conversation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum PermissionTarget {
    Choose(String),
    RestoreOnClear,
}

/// The request ID outlives its viewer for reconciliation. It confers no
/// authority to replay a write whose answer may have gone missing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingPermissionChange {
    pub request: [u8; 16],
    pub choice: String,
    pub dispatched: bool,
}

/// The same projection feeds the prompt strip and the built-in command.
/// No binding means display only, including after restoring an old record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionOffer {
    pub binding: Option<PermissionBinding>,
    pub scope: PermissionScope,
    pub choices: Vec<PermissionChoice>,
    pub current: Option<String>,
    pub pending: Option<PendingPermissionChange>,
    pub summary: PermissionSummary,

    pub restore_on_clear: Option<PermissionChoice>,
    /// A reason to refuse every choice. A clear has its own reasons, since
    /// it can go ahead over background work or without a list of choices.
    pub unavailable: Option<String>,
    /// A reason to refuse `RestoreOnClear`, in the words an ordinary refused
    /// `/clear` uses. Absent when there is nothing to restore.
    pub clear_unavailable: Option<String>,
}

impl PermissionChoice {
    fn validate(&self) -> Result<(), DirectAgentError> {
        check_id("permission setting id", &self.id)?;
        check_label("permission setting name", &self.name)?;
        if self.name.trim().is_empty() {
            return Err(bound!("missing permission setting name"));
        }
        if let Some(reason) = &self.explanation {
            check_label("permission explanation", reason)?;
        }
        Ok(())
    }
}

impl PermissionOffer {
    /// Validate every identity before making even the first row actionable.
    /// Duplicate names remain legal for explicit selection by ID.
    pub fn validate(&self) -> Result<(), DirectAgentError> {
        if self.choices.len() > MAX_PERMISSION_CHOICES {
            return Err(bound!("too many permission settings"));
        }
        let mut ids = std::collections::HashSet::new();
        for choice in &self.choices {
            choice.validate()?;
            if !ids.insert(choice.id.as_str()) {
                return Err(bound!("duplicate permission setting id"));
            }
        }
        if let Some(reason) = &self.unavailable {
            check_label("permission availability", reason)?;
        }
        if let Some(reason) = &self.clear_unavailable {
            check_label("clear availability", reason)?;
        }
        if let Some(current) = &self.current {
            check_id("current permission setting", current)?;
        }
        if let Some(pending) = &self.pending {
            check_id("pending permission setting", &pending.choice)?;
            if self.binding.is_some() && !ids.contains(pending.choice.as_str()) {
                return Err(bound!("unlisted pending permission setting"));
            }
        }
        if let Some(restore) = &self.restore_on_clear {
            restore.validate()?;
        }
        if serde_json::to_vec(self).map_or(true, |bytes| bytes.len() > MAX_PERMISSION_OFFER_BYTES) {
            return Err(bound!("permission settings exceed their byte budget"));
        }
        Ok(())
    }

    /// Whether a clear can restore the launch permissions now. Nothing about
    /// the choices matters here, only what would refuse any `/clear`.
    pub fn can_restore(&self) -> bool {
        self.restore_on_clear.is_some() && self.clear_unavailable.is_none()
    }

    /// Whether a viewer could act on this offer at all. Withhold the binding
    /// otherwise, so a stale screen has nothing to send.
    pub fn actionable(&self) -> bool {
        self.unavailable.is_none() || self.can_restore()
    }

    /// The shared check is deliberately independent of display text.
    /// A staged change can be replaced or cancelled by choosing the
    /// current setting. A dispatched change cannot be superseded.
    pub fn permits(&self, change: &PermissionChange) -> bool {
        if self.binding != Some(change.binding)
            || self.validate().is_err()
            || self
                .pending
                .as_ref()
                .is_some_and(|p| p.dispatched || p.request == change.request)
        {
            return false;
        }
        match &change.target {
            PermissionTarget::RestoreOnClear => self.can_restore(),
            PermissionTarget::Choose(id) => {
                if self.unavailable.is_some() {
                    return false;
                }
                let selected = self
                    .pending
                    .as_ref()
                    .map(|p| &p.choice)
                    .or(self.current.as_ref());
                selected != Some(id) && self.choices.iter().any(|choice| choice.id == *id)
            }
        }
    }
}
