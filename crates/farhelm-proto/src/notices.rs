//! Shared notices: persistent conditions about a host or Farhelm, as `GET /api/notices` serves them and the UI
//! channel pushes them.
//!
//! The helm owns these conditions (its notices module records and resolves them); this module only holds their shape,
//! so the helm's serializer and the GUI's decoder are the same type rather than two copies that can drift.

use serde::{Deserialize, Serialize};

/// Identifies a session problem saved in the bell (R-068V0).
/// The notice's detail holds the reason. Matching the action to a row needs the ID,
/// since two sessions can have the same title.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LateProblem {
    /// An agent's Replace can report a problem while the app is still
    /// waiting for its own Replace of the same session (R-0AM7N).
    /// Older notices predate agent replacement and belong to the app.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub agent_replace: bool,
    pub action: LateAction,
    pub outcome: LateOutcome,
    /// Full public reference on the original host entry (R-C8037). Creates have no
    /// session yet, and notices saved before this field was added omit it too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Only a close names a tab. Two closes in one session can be waiting
    /// independently, so the session ID alone can't identify the request (R-RY5HT).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab_id: Option<String>,
    /// Host text captured at dispatch, since the session may be gone or renamed
    /// by the time the notice is read. A create carries its intended name.
    /// An existing session without a listed title falls back to its ID.
    pub session_title: String,
}

/// A session action has the same identity in a [`LateProblem`] and on a
/// [`SessionRow`](crate::ui_channel::SessionRow) reporting a late success.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum LateAction {
    Delete,
    Replace,
    /// The app's plain Stop of one session. Stop and suspend reports elsewhere.
    Stop,
    /// Includes “Restart with…”.
    Restart,
    Rename,
    /// New, Clone or quick launch on an existing host.
    Create,
    OpenTab,
    CloseTab,
}

/// How a [`LateProblem`]'s operation ended. They are never merged: calling an unknown outcome a failure would tell the
/// user that a session still exists when it may not, and calling a partial one a failure would tell them that nothing
/// was done.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LateOutcome {
    /// It is known that the operation did not complete.
    Failed,
    /// The request was sent, or may have been, and no usable answer came, so the operation may have completed.
    Unconfirmed,
    /// The operation finished, but part of what it had to do was not done, and the detail names that part. Today that
    /// is a Stop that could not close or check every tab. A Delete's own cleanup notice has no [`LateProblem`] at all.
    Partial,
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
    /// The host itself was the target, even when the user started Delete
    /// from a session. No one session describes what they asked to remove.
    LateEnvironmentDeleteFailed {
        provider: crate::ProviderKind,
        detail: String,
    },
    /// A Delete (including a Replace's source removal) reported cleanup details,
    /// even if the reply was timely. Also carries any session action's
    /// [`LateProblem`] as a separate notice (R-068V0).
    /// The historical name is part of the stored format.
    LateDelete {
        /// The supervisor names any checkout left behind and explains other cleanup outcomes.
        /// With a `problem`, why the operation failed or could not be confirmed instead,
        /// or why Stop could not close or check all tabs.
        detail: String,
        /// Absent when the Delete succeeded and `detail` is about its cleanup, which is
        /// also what every notice saved without this field means.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        problem: Option<LateProblem>,
        /// Cleanup notices have no `problem` to hold the title. Older ones
        /// recorded only the detail, so their session may no longer be known.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session_title: Option<String>,
        /// Whole host paths for copying. Never reconstruct them from `detail`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        paths: Vec<String>,
    },
    /// Cleanup removed the environment before the helm saved this app-wide notice.
    /// Keep the place as it was named at launch. Even the container host
    /// can be gone by the time the user reads the notice.
    AgentEnvironmentLaunchFailed {
        recipe: String,
        provider: crate::ProviderKind,
        place_name: Option<String>,
        /// The bounded error without the progress report's "Not launched." lead.
        reason: String,
    },
    // `agent_blocked`, the notice `farhelm agent notify` once raised, is gone: a blocked agent now marks its session
    // blocked in the session list instead (`SessionRow::blocked`). The helm deletes the old rows when it upgrades its
    // database and skips any it still finds, so no client meets the kind.
}

impl NoticeContent {
    /// A late problem keeps its title inside the problem, as in existing
    /// saved rows. Only a cleanup notice uses the separate title field.
    pub fn late_session_title(&self) -> Option<&str> {
        match self {
            Self::LateDelete {
                problem: Some(problem),
                ..
            } => Some(&problem.session_title),
            Self::LateDelete { session_title, .. } => session_title.as_deref(),
            _ => None,
        }
    }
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

/// The helm reads these snapshots back after an upgrade. A saved problem
/// must keep its title and an older cleanup must acquire neither a title
/// nor paths inferred from its prose.
#[cfg(test)]
#[farhelm_testtrace::test]
fn late_delete_preserves_saved_problems_and_optional_cleanup_context() {
    use serde_json::json;
    let cleanup = json!({"kind": "late_delete", "detail": "left /work/bar in place"});
    let problem = json!({
        "kind": "late_delete", "detail": "busy",
        "problem": {"action": "delete", "outcome": "failed", "session_title": "Build"}
    });
    let mut named = cleanup.clone();
    named["session_title"] = json!("Check");
    named["paths"] = json!(["/work/bar"]);
    for (row, title) in [
        (cleanup, None),
        (problem, Some("Build")),
        (named, Some("Check")),
    ] {
        let notice: NoticeContent = serde_json::from_value(row.clone()).unwrap();
        assert_eq!(notice.late_session_title(), title);
        assert_eq!(serde_json::to_value(notice).unwrap(), row);
    }
}
