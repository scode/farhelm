//! Which key reaches what: the one place that decides what an answer from
//! Tensorlake proves about something this helm recorded there.
//!
//! Farhelm keeps one API key, and the user can replace it with a key of
//! another project. Asked with that key, Tensorlake says "not found" about a
//! sandbox that still runs, and still costs money, in the first project. So
//! "not found" ends a record only under a key known to reach the entry, or,
//! for a create without an answer, under the key that sent it (R-2665F,
//! R-YY269, R-689P5).
//!
//! For that, each record keeps the [`KeyFingerprint`] of such a key next to
//! it (R-A9HEB): a host in its `hosts` row, a recipe in
//! [`crate::environment::recipes::RecipeState`]. [`settle`] compares it with
//! the key a request used. A record without one, from before Farhelm kept
//! them, is a record whose key is unknown, and nothing but an answer about the
//! entry settles it.
//!
//! What cannot be confirmed is [`Unconfirmed`], a type of its own, because
//! only that may lead to the offer to forget an entry. An outage may not.

use super::api::{ApiKey, SandboxInfo, TensorlakeApi, TensorlakeError};
use crate::store::TensorlakeBinding;
use serde::{Deserialize, Serialize};

/// A one-way fingerprint of an API key, kept with each record so that a later
/// answer can be judged after the key was replaced. It never leaves the helm:
/// no reply, log line or configuration export carries it, and `Debug` hides it
/// so that a formatted record cannot either.
#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct KeyFingerprint(String);

impl KeyFingerprint {
    /// The stored spelling, for a database column.
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    /// Read back a stored spelling. Text this build did not write matches no
    /// key, which leaves the entry's key unknown: the safe side.
    pub(crate) fn stored(text: String) -> Self {
        Self(text)
    }
}

impl std::fmt::Debug for KeyFingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("KeyFingerprint(..)")
    }
}

impl ApiKey {
    /// What to record beside an entry this key reaches, or a create it sends.
    pub(crate) fn fingerprint(&self) -> KeyFingerprint {
        KeyFingerprint(
            self.cleanup_digest()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect(),
        )
    }
}

/// The fingerprint of the key a test saves, for records it plants as if that
/// key had made them.
#[cfg(test)]
pub(crate) fn fingerprint_of(key: &str) -> KeyFingerprint {
    ApiKey::new(key.into()).fingerprint()
}

/// Why no saved key can confirm what became of a recorded entry. Every case
/// can be cleared by saving another key, and every case may lead to the offer
/// to forget the entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unconfirmed {
    /// The account was read and holds no key.
    NoKey,
    /// Tensorlake refused the key (401 or 403).
    Rejected(TensorlakeError),
    /// "Not found", from a key not known to reach the entry.
    NotSeen,
}

impl Unconfirmed {
    /// The reason in words. `what` names the entry, or several of them. Only a
    /// rejected key's reason can end with a period, because it quotes
    /// Tensorlake; [`farhelm_proto::text::sentence_gap`] joins the next
    /// sentence to either kind.
    pub(crate) fn reason(&self, what: &str) -> String {
        match self {
            Self::NoKey => "No Tensorlake API key is saved".into(),
            Self::Rejected(error) => error.to_string(),
            Self::NotSeen => format!("The saved Tensorlake API key can't see {what}"),
        }
    }
}

/// Why asking about a recorded entry settled nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unsettled {
    /// Another key might settle it.
    Unconfirmed(Unconfirmed),
    /// An ordinary failure: an outage, a rate limit, an unreadable reply, a
    /// refused request. Trying again might settle it.
    Failed(TensorlakeError),
}

impl From<TensorlakeError> for Unsettled {
    /// For the steps that follow an answer about the entry. The key is known
    /// to reach it by then, so whatever fails is an ordinary failure.
    fn from(error: TensorlakeError) -> Self {
        Self::Failed(error)
    }
}

impl std::fmt::Display for Unsettled {
    /// For the helm's log, which names the entry beside it.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unconfirmed(why) => f.write_str(&why.reason("it")),
            Self::Failed(error) => error.fmt(f),
        }
    }
}

/// What a settled question found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Settled<T> {
    /// Tensorlake answered about the entry, so the key that asked reaches it.
    Reached(T),
    /// It is gone, and the key that says so would have seen it.
    Gone,
}

/// Judge one answer about a recorded entry. `recorded` is the fingerprint kept
/// with it, and `key` the key the request used.
///
/// Ask once per operation, at its first request about the entry. After an
/// answer the key is known to reach it, and later steps may read "not found"
/// as done.
pub(crate) fn settle<T>(
    recorded: Option<&KeyFingerprint>,
    key: &ApiKey,
    answer: Result<T, TensorlakeError>,
) -> Result<Settled<T>, Unsettled> {
    match answer {
        Ok(answer) => Ok(Settled::Reached(answer)),
        Err(TensorlakeError::NotFound { .. }) if recorded == Some(&key.fingerprint()) => {
            Ok(Settled::Gone)
        }
        Err(TensorlakeError::NotFound { .. }) => Err(Unsettled::Unconfirmed(Unconfirmed::NotSeen)),
        Err(error @ TensorlakeError::Auth { .. }) => {
            Err(Unsettled::Unconfirmed(Unconfirmed::Rejected(error)))
        }
        Err(
            error @ (TensorlakeError::Conflict { .. }
            | TensorlakeError::Refused { .. }
            | TensorlakeError::Status { .. }
            | TensorlakeError::Transport(_)
            | TensorlakeError::Decode),
        ) => Err(Unsettled::Failed(error)),
    }
}

/// Whether a create sent at `sent` may still produce a sandbox that no lookup
/// finds yet. Until then a missing name says nothing under any key, so nobody
/// is offered to forget the create either.
pub(crate) fn may_still_appear(sent: i64) -> bool {
    crate::environment::recipes::now_secs() < sent + crate::environment::build::CREATE_SETTLE_SECS
}

/// The sandbox recorded for a host, or `None` if there is none.
///
/// Setup and creation share this, so that both read "not found" the same way.
/// It is `None` for a saved ID that the sandbox's own key no longer finds, for
/// a create that its own key settles as absent or that may still appear, and
/// for a host that never sent one. The caller tells those apart from the
/// binding. Anything else missing is [`Unconfirmed`]: setup must then neither
/// start billed work nor conclude that the sandbox is gone.
pub(crate) async fn find_recorded(
    api: &dyn TensorlakeApi,
    key: &ApiKey,
    binding: &TensorlakeBinding,
) -> Result<Option<SandboxInfo>, Unsettled> {
    let lookup = binding.sandbox_id.as_deref().unwrap_or(&binding.sandbox);
    let answer = api.get_sandbox(key, lookup).await;
    let undecided =
        binding.sandbox_id.is_none() && binding.pending_create_at.is_none_or(may_still_appear);
    if undecided {
        return match answer {
            Ok(found) => Ok(Some(found)),
            Err(TensorlakeError::NotFound { .. }) => Ok(None),
            Err(error) => Err(Unsettled::Failed(error)),
        };
    }
    match settle(binding.key.as_ref(), key, answer)? {
        Settled::Reached(found) => Ok(Some(found)),
        Settled::Gone => Ok(None),
    }
}
