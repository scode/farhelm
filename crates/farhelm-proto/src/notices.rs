//! Shared notices: persistent conditions about a host or Farhelm, as `GET /api/notices` serves them and the UI
//! channel pushes them.
//!
//! The helm owns these conditions (its notices module records and resolves them); this module only holds their shape,
//! so the helm's serializer and the GUI's decoder are the same type rather than two copies that can drift.

use serde::{Deserialize, Serialize};

/// A Delete or Replace that ended after its reply deadline without succeeding. Beside the notice's detail, which says
/// why, this is what the user needs to recognize the operation, since the request that started it is long answered.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LateProblem {
    pub action: LateAction,
    pub outcome: LateOutcome,
    /// The session's title when the request began, or its ID when it had none listed. A copy, because the session may
    /// be gone or renamed by the time the notice is read. Host text.
    pub session_title: String,
}

/// The session operation a [`LateProblem`] is about.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LateAction {
    Delete,
    Replace,
}

/// How a [`LateProblem`]'s operation ended. The two are never merged: calling an unknown outcome a failure would tell
/// the user that a session still exists when it may not.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LateOutcome {
    /// It is known that the operation did not complete.
    Failed,
    /// The request was sent, or may have been, and no usable answer came, so the operation may have completed.
    Unconfirmed,
}

/// The last-known condition. Stuck trash keeps the last measured size even if a later measurement is missing.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NoticeContent {
    StuckTrash {
        checkout_id: String,
        name: String,
        repository: String,
        bytes: Option<u64>,
        reason: String,
        at: i64,
    },
    HostSessionLimit,
    FleetSessionLimit,
    /// The desktop kept its inherited PATH after its interactive login shell lookup failed.
    DesktopLoginPathUnavailable,
    /// A signed feed added announcements that are waiting to be shown.
    NewAnnouncement,
    /// A Delete reported cleanup details the user must see: one that finished after
    /// the reply deadline, or any Delete an agent asked for. Or a user's Delete or
    /// Replace ended after that deadline without succeeding.
    LateDelete {
        /// The supervisor names any checkout left behind and explains other cleanup outcomes.
        /// With a `problem`, why the operation failed or could not be confirmed instead.
        detail: String,
        /// Absent when the Delete succeeded and `detail` is about its cleanup, which is
        /// also what every notice saved without this field means.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        problem: Option<LateProblem>,
    },
    // `agent_blocked`, the notice `farhelm agent notify` once raised, is gone: a blocked agent now marks its session
    // blocked in the session list instead (`SessionRow::blocked`). The helm deletes the old rows when it upgrades its
    // database and skips any it still finds, so no client meets the kind.
}

/// Stable identity and first observation belong to the notice, not to each removal attempt. Resolved notices are
/// always served as read.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Notice {
    pub id: i64,
    /// The registry id for a host condition. An app-wide condition has no host.
    pub host: Option<i64>,
    pub raised_at: i64,
    pub read: bool,
    pub resolved: bool,
    pub content: NoticeContent,
}
