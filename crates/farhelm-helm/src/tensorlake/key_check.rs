//! What an API key could lose sight of, asked before the user saves it.
//!
//! A key of another Tensorlake project reaches nothing that Farhelm recorded
//! under the old one. After the save, those sandboxes and snapshots can cost
//! money while Farhelm can neither show their state nor delete them. So the
//! app checks a typed key first and asks the user if anything is left over
//! (R-QAZZH, R-VT9RJ).
//!
//! The check only informs that question. It saves no key, and records nothing
//! about the typed one, which the user may still discard. It does use the
//! moment to settle entries from before Farhelm recorded keys: the key still
//! saved is about to be replaced, and only an answer to it can show later that
//! a "not found" means gone (R-ATE0W).

use super::api::{ApiKey, TensorlakeApi, TensorlakeError};
use super::config::{Config, helm_tag};
use super::reach::{KeyFingerprint, Settled, settle};
use crate::AppState;
use crate::store::HostId;
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use farhelm_proto::tensorlake::{
    CheckKey, KeyCheck, MachineRecord, MachineRole, RecordedEntry, SaveSettings,
};
use std::sync::Arc;

/// `POST /api/tensorlake/check-key`: which recorded sandboxes and snapshots
/// the key in the body was not confirmed to reach.
///
/// Answers within the host reply bound, counted from here: all lookups run at
/// once and share it, and one without an answer by then counts as not
/// confirmed. Without anything recorded, or for the key that is already saved,
/// it asks Tensorlake nothing.
///
/// A key the save would refuse is refused here in the same words. Neither
/// those nor the reply for malformed JSON quote the body, which holds a key.
pub(crate) async fn check_key(
    State(state): State<Arc<AppState>>,
    body: Result<Json<CheckKey>, JsonRejection>,
) -> Response {
    let reply_by = tokio::time::Instant::now() + crate::sessions::HOST_REPLY_BOUND;
    let Ok(Json(CheckKey { api_key })) = body else {
        return (StatusCode::BAD_REQUEST, "invalid Tensorlake key check").into_response();
    };
    let unreadable = |error: anyhow::Error| {
        crate::store::warn_storage(
            "could not read the recorded Tensorlake sandboxes and snapshots to check a key",
            &error,
        );
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Couldn't read Farhelm's recorded Tensorlake sandboxes and snapshots.",
        )
            .into_response()
    };
    let current = match state.store.tensorlake_config().await {
        Ok(config) => config,
        Err(error) => return unreadable(error),
    };
    let saved = current.api_key();
    let save = SaveSettings {
        api_key: Some(api_key),
        ..SaveSettings::default()
    };
    let typed = match Config::saved(current, save) {
        Ok(config) => config.api_key(),
        Err(reason) => return (StatusCode::BAD_REQUEST, reason).into_response(),
    };
    let same = |one: &ApiKey, other: &ApiKey| one.fingerprint() == other.fingerprint();
    let Some(typed) = typed.filter(|typed| !saved.as_ref().is_some_and(|saved| same(typed, saved)))
    else {
        return Json(KeyCheck::default()).into_response();
    };
    match unconfirmed_by(&state, &typed, saved.as_ref(), reply_by).await {
        Ok(unconfirmed) => Json(KeyCheck { unconfirmed }).into_response(),
        Err(error) => unreadable(error),
    }
}

/// Where a recorded entry is kept, to note a key beside it.
enum Owner {
    Host(HostId),
    Recipe(String),
}

/// One recorded entry, with what its lookup needs.
struct Recorded {
    owner: Owner,
    entry: RecordedEntry,
    lookup: Lookup,
    /// The fingerprint kept with it.
    key: Option<KeyFingerprint>,
}

/// How to ask Tensorlake about an entry.
enum Lookup {
    SandboxId(String),
    /// An unanswered create. `ambiguous` means that the name may belong to
    /// another machine, so only the key that sent the create can tell.
    SandboxName {
        name: String,
        ambiguous: bool,
    },
    SnapshotId(String),
}

impl Lookup {
    /// The ID that a key can be recorded for. A create has none yet.
    fn id(&self) -> Option<&str> {
        match self {
            Self::SandboxId(id) | Self::SnapshotId(id) => Some(id),
            Self::SandboxName { .. } => None,
        }
    }
}

/// Ask about every recorded entry with `typed`, and return those it does not
/// confirm, in the order they are recorded.
async fn unconfirmed_by(
    state: &AppState,
    typed: &ApiKey,
    saved: Option<&ApiKey>,
    reply_by: tokio::time::Instant,
) -> anyhow::Result<Vec<RecordedEntry>> {
    let recorded = recorded(state).await?;
    let api = state.tensorlake.api();
    let answers = futures_util::future::join_all(recorded.iter().map(|recorded| async move {
        // Only an ID gets the saved key: a create's key is the one that sent
        // it, and finding something by name does not make it that one.
        let for_old_entry =
            saved.filter(|_| recorded.key.is_none() && recorded.lookup.id().is_some());
        let with_saved = async {
            match for_old_entry {
                Some(saved) => ask(api, saved, recorded, reply_by).await,
                None => None,
            }
        };
        tokio::join!(ask(api, typed, recorded, reply_by), with_saved)
    }))
    .await;
    let mut unconfirmed = Vec::new();
    for (recorded, (with_typed, with_saved)) in recorded.into_iter().zip(answers) {
        if let (Some(Settled::Reached(())), Some(saved)) = (with_saved, saved) {
            note(state, &recorded, saved.fingerprint()).await;
        }
        if with_typed.is_none() {
            unconfirmed.push(recorded.entry);
        }
    }
    Ok(unconfirmed)
}

/// Ask about one entry. `None` is every way of not knowing: "not found" from a
/// key that might not see it, a refusal, an outage, and no answer in time.
async fn ask(
    api: &dyn TensorlakeApi,
    key: &ApiKey,
    recorded: &Recorded,
    reply_by: tokio::time::Instant,
) -> Option<Settled<()>> {
    let sandbox = async |name: &str| api.get_sandbox(key, name).await.map(drop);
    let answer = tokio::time::timeout_at(reply_by, async {
        match &recorded.lookup {
            Lookup::SandboxName { name, .. } => sandbox(name).await,
            Lookup::SandboxId(id) => sandbox(id).await,
            Lookup::SnapshotId(id) => api.get_snapshot(key, id).await.map(drop),
        }
    });
    let sent_by_this_key = recorded.key.as_ref() == Some(&key.fingerprint());
    if matches!(
        recorded.lookup,
        Lookup::SandboxName {
            ambiguous: true,
            ..
        }
    ) && !sent_by_this_key
    {
        return None;
    }
    let answer: Result<(), TensorlakeError> = answer.await.ok()?;
    settle(recorded.key.as_ref(), key, answer).ok()
}

/// Keep the saved key beside an entry it was just seen to reach, unless the
/// entry got a key meanwhile: this answer can be 20 seconds old. The check
/// does not depend on it, so a failed write is only logged.
async fn note(state: &AppState, recorded: &Recorded, key: KeyFingerprint) {
    let Some(id) = recorded.lookup.id() else {
        return;
    };
    let noted = match &recorded.owner {
        Owner::Host(host) => state
            .store
            .note_tensorlake_key(*host, id, &key, false)
            .await
            .map(drop),
        Owner::Recipe(recipe) => {
            let id = id.to_string();
            state
                .store
                .update_tensorlake_recipe_state(recipe, move |_, state| {
                    // An ID that is no longer recorded is pruned by the write.
                    state.tensorlake_keys.entry(id).or_insert(key);
                })
                .await
                .map(drop)
        }
    };
    if let Err(error) = noted {
        crate::store::warn_storage(
            "could not record which Tensorlake key reaches an entry",
            &error,
        );
    }
}

/// Everything this helm records at Tensorlake: the sandboxes behind hosts, and
/// each recipe's machines, creates and snapshots. A host that never sent a
/// create records nothing there.
async fn recorded(state: &AppState) -> anyhow::Result<Vec<Recorded>> {
    let tag = helm_tag(&state.store.registry_namespace().await?);
    let mut entries = Vec::new();
    for host in state.store.list_hosts().await? {
        let Some(binding) = host.tensorlake else {
            continue;
        };
        let lookup = match (binding.sandbox_id, binding.pending_create_at) {
            (Some(id), _) => Lookup::SandboxId(id),
            // A host's sandbox name ends in a random suffix, so no other
            // project has it by accident.
            (None, Some(_)) => Lookup::SandboxName {
                name: binding.sandbox.clone(),
                ambiguous: false,
            },
            (None, None) => continue,
        };
        entries.push(Recorded {
            owner: Owner::Host(host.id),
            entry: RecordedEntry::HostSandbox {
                name: binding.sandbox,
            },
            lookup,
            key: binding.key,
        });
    }
    for (recipe, _, state) in state.store.tensorlake_recipe_rows().await? {
        let set_aside =
            |role: MachineRole| state.set_aside.iter().any(|entry| entry.role() == role);
        for (entry, key) in state.tensorlake_entries(&recipe, &tag) {
            let lookup = match &entry {
                RecordedEntry::Machine {
                    record: MachineRecord::Id { id },
                    ..
                } => Lookup::SandboxId(id.clone()),
                RecordedEntry::Machine {
                    record: MachineRecord::Create { .. },
                    role,
                    name,
                    ..
                } => Lookup::SandboxName {
                    name: name.clone(),
                    ambiguous: set_aside(*role),
                },
                RecordedEntry::Snapshot { id, .. } => Lookup::SnapshotId(id.clone()),
                RecordedEntry::HostSandbox { .. } => continue,
            };
            entries.push(Recorded {
                owner: Owner::Recipe(recipe.clone()),
                entry,
                lookup,
                key,
            });
        }
    }
    Ok(entries)
}
