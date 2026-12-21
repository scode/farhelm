//! A write-only catalog: callers can replace secrets but can only read metadata.
//!
//! Secret-bearing rows never implement Debug or Serialize. JSON errors can
//! quote pasted tokens. Only local storage causes go to the log (R-TD045).
//!
//! Two kinds of consumer select catalog entries by name: environment recipes
//! (`tensorlake_recipes.spec_json`) and ordinary SSH hosts' own choices
//! (`hosts.credentials_json`, [`StoredHostCredentials`]). Both store the same
//! selection shape, are admitted by the same transactional reference check
//! ([`check_references`]), and both count as uses ([`users`]) that block a
//! credential's deletion.

use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use farhelm_proto::credentials::{
    CreateCredential, Credential, CredentialKind, SaveCredential, check_secret,
};
use farhelm_proto::recipes::EndpointView;
use farhelm_proto::ui_channel::{HostCredentialsView, SaveHostCredentials};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::{
    AppState,
    environment::recipes::{StoredEndpoint, resolve_endpoint},
    store::{HelmStore, HostKind},
};

/// A request-size cap applied before decoding, far above any valid request:
/// every credential value is a token of at most 4096 bytes, checked after
/// decoding by the same validation the client runs. The headroom dates from
/// when the catalog also took pasted Codex login files (up to 64 KiB, more once
/// JSON-escaped); the value check, not this cap, is what refuses an oversized
/// token.
pub(crate) const BODY_LIMIT: usize = 512 * 1024;

/// Refusals are fixed text: neither a malformed paste nor a storage failure
/// has authority to put credential contents into a response or a log.
#[derive(Debug)]
pub(crate) enum Refusal {
    Invalid(&'static str),
    Exists,
    Missing,
    InUse,
    Storage,
}

impl Refusal {
    /// Keep the local database cause available for diagnosis without
    /// carrying it into the catalog's fixed HTTP 500.
    fn storage(error: anyhow::Error) -> Self {
        crate::store::warn_storage("could not access the credential catalog", &error);
        Self::Storage
    }

    fn response(self) -> Response {
        let (status, reason) = match self {
            Self::Invalid(reason) => (StatusCode::BAD_REQUEST, reason),
            Self::Exists => (StatusCode::CONFLICT, "a credential already has that name"),
            Self::Missing => (StatusCode::NOT_FOUND, "the credential no longer exists"),
            Self::InUse => (
                StatusCode::CONFLICT,
                "a recipe or SSH host uses this credential; choose another credential there \
                 before deleting it",
            ),
            Self::Storage => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Farhelm could not access the credential catalog",
            ),
        };
        (status, reason).into_response()
    }
}

/// Decode only the non-secret columns selected by catalog reads.
fn metadata(row: &rusqlite::Row<'_>) -> rusqlite::Result<Credential> {
    let kind: String = row.get(1)?;
    let kind = serde_json::from_str(&kind).map_err(|_| rusqlite::Error::InvalidQuery)?;
    Ok(Credential {
        name: row.get(0)?,
        kind,
        created_at: row.get(2)?,
        updated_at: row.get(3)?,
        revision: u64::try_from(row.get::<_, i64>(4)?)
            .map_err(|_| rusqlite::Error::InvalidQuery)?,
        used_by: Vec::new(),
        used_by_hosts: Vec::new(),
    })
}

impl HelmStore {
    /// List metadata without even selecting the secret column.
    pub(crate) async fn credentials(&self) -> Result<Vec<Credential>, Refusal> {
        self.conn()
            .call("credential metadata read", |conn| {
                let mut statement = conn.prepare(
                    "SELECT name, kind, created_at, updated_at, revision
                     FROM credentials ORDER BY name",
                )?;
                let mut rows = statement
                    .query_map([], metadata)?
                    .collect::<Result<Vec<_>, _>>()?;
                for row in &mut rows {
                    let users = users(conn, &row.name)?;
                    row.used_by = users.recipes;
                    row.used_by_hosts = users.hosts;
                }
                Ok(rows)
            })
            .await
            .map_err(Refusal::storage)
    }

    /// Create a fixed name and kind, refusing collisions instead of replacing
    /// whatever another Settings window saved under that name.
    pub(crate) async fn create_credential(
        &self,
        create: CreateCredential,
    ) -> Result<Credential, Refusal> {
        farhelm_proto::tensorlake::recipes::check_recipe_name(&create.name)
            .map_err(|_| Refusal::Invalid("credential names use lowercase letters, digits and hyphens, start with a letter, end with a letter or digit, and have at most 32 characters"))?;
        check_secret(create.kind, &create.secret).map_err(Refusal::Invalid)?;
        let name = create.name;
        let kind = serde_json::to_string(&create.kind).map_err(|_| Refusal::Storage)?;
        let secret = create.secret.trim().to_owned();
        // Names can be reused after deletion and revisions restart at one.
        // Delivery must distinguish that new credential from an old seed.
        let incarnation = uuid::Uuid::new_v4().to_string();
        let now = crate::environment::recipes::now_secs();
        self.conn()
            .call("credential create", move |conn| {
                let tx =
                    conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                let inserted = tx.execute(
                    "INSERT INTO credentials (name, kind, secret, created_at, updated_at, revision, incarnation)
                     VALUES (?1, ?2, ?3, ?4, ?4, 1, ?5) ON CONFLICT (name) DO NOTHING",
                    params![name, kind, secret, now, incarnation],
                )?;
                if inserted == 0 {
                    return Ok(Err(Refusal::Exists));
                }
                // A second Settings window may replace or delete immediately
                // after commit; acknowledge precisely the row this save made.
                let row = read_metadata(&tx, &name)?;
                tx.commit()?;
                Ok(Ok(row))
            })
            .await
            .map_err(Refusal::storage)?
    }

    /// Resolve a blank replacement against the current row under the same
    /// immediate transaction as the write. Revisions never wrap or become REAL
    /// when SQLite's signed integer range has been exhausted.
    pub(crate) async fn save_credential(
        &self,
        name: String,
        save: SaveCredential,
    ) -> Result<Credential, Refusal> {
        self.conn()
            .call("credential replacement", move |conn| {
                let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                let previous: Option<(String, i64)> = tx
                    .query_row(
                        "SELECT kind, revision FROM credentials WHERE name = ?1",
                        [&name],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()?;
                let Some((kind, revision)) = previous else {
                    return Ok(Err(Refusal::Missing));
                };
                if let Some(secret) = save.secret.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                    let kind: CredentialKind = serde_json::from_str(&kind)?;
                    if let Err(reason) = check_secret(kind, secret) {
                        return Ok(Err(Refusal::Invalid(reason)));
                    }
                    let Some(next) = revision.checked_add(1) else {
                        return Ok(Err(Refusal::Storage));
                    };
                    tx.execute(
                        "UPDATE credentials SET secret = ?2, updated_at = ?3, revision = ?4 WHERE name = ?1",
                        params![name, secret, crate::environment::recipes::now_secs(), next],
                    )?;
                }
                let row = read_metadata(&tx, &name)?;
                tx.commit()?;
                Ok(Ok(row))
            })
            .await
            .map_err(Refusal::storage)?
    }

    /// Refuse deletion while any recipe or ordinary SSH host names the
    /// credential. The immediate transaction also excludes a recipe or host
    /// credential writer admitting a new reference.
    pub(crate) async fn delete_credential(&self, name: String) -> Result<(), Refusal> {
        let deleted = self
            .conn()
            .call("credential delete", move |conn| {
                let tx =
                    conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                if !users(&tx, &name)?.is_empty() {
                    return Ok(Err(Refusal::InUse));
                }
                let deleted = tx.execute("DELETE FROM credentials WHERE name = ?1", [name])?;
                tx.commit()?;
                Ok(Ok(deleted))
            })
            .await
            .map_err(Refusal::storage)??;
        if deleted == 0 {
            Err(Refusal::Missing)
        } else {
            Ok(())
        }
    }
}

/// Read the acknowledgement while its writer still excludes competing edits.
fn read_metadata(conn: &rusqlite::Connection, name: &str) -> rusqlite::Result<Credential> {
    let mut row = conn.query_row(
        "SELECT name, kind, created_at, updated_at, revision FROM credentials WHERE name = ?1",
        [name],
        metadata,
    )?;
    let users = users(conn, name)?;
    row.used_by = users.recipes;
    row.used_by_hosts = users.hosts;
    Ok(row)
}

/// Who selects one credential: the two lists a catalog entry reports and
/// whose emptiness admits its deletion.
#[derive(Debug, Default)]
struct Users {
    /// Recipe names, sorted.
    recipes: Vec<String>,
    /// Ordinary SSH hosts' display names (alias, else destination), sorted.
    hosts: Vec<String>,
}

impl Users {
    fn is_empty(&self) -> bool {
        self.recipes.is_empty() && self.hosts.is_empty()
    }
}

/// The same reference query feeds metadata and delete admission. Recipe and
/// host credential writers validate references under an immediate transaction
/// too, so independent connections cannot leave a saved recipe or host
/// pointing at a deleted credential.
///
/// Both stores hold the same selection shape (`claude` / `codex` endpoints
/// with an optional `token_credential`, and `github_token_credential`), so
/// one set of JSON paths reads both. Only ordinary SSH rows can carry
/// `hosts.credentials_json` (the schema's CHECK), which is why every host
/// found here is named as an SSH host is.
///
/// A host whose stored choices are not well-formed JSON names nothing here,
/// as it selects nothing in the host listing (R-KYHFQ). The schema's CHECK
/// keeps such a value out, but not from a row edited with CHECKs off, and
/// `json_extract` raises on one: unguarded, a single bad row would fail the
/// whole catalog listing and every credential deletion.
///
/// The guard is validity, not shape. A host value that is valid JSON but does
/// not decode as the stored choices still names the host here when one of the
/// paths matches, while the host listing (`HelmStore::host_credentials`) drops
/// that value, so `used_by_hosts` can name a host whose Host settings show
/// nothing selected. The CHECK admits only valid JSON on SSH rows and
/// `save_host_credentials`, the only writer of a non-NULL value (adoption
/// writes NULL), stores the serialized choices, so in practice only a hand
/// edit, or a downgrade past a change to a known field's shape, reaches that
/// state.
fn users(conn: &rusqlite::Connection, name: &str) -> rusqlite::Result<Users> {
    let mut statement = conn.prepare(
        "SELECT name FROM tensorlake_recipes
         WHERE json_extract(spec_json, '$.claude.token_credential') = ?1
            OR json_extract(spec_json, '$.codex.token_credential') = ?1
            OR json_extract(spec_json, '$.github_token_credential') = ?1 ORDER BY name",
    )?;
    let recipes = statement
        .query_map([name], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    // CASE rather than `json_valid(...) AND ...`: SQLite does not promise to
    // evaluate AND's operands in order, so only CASE keeps `json_extract`
    // away from a malformed value. `json_valid(NULL)` is NULL, so a host that
    // selects nothing falls through to the CASE's NULL as well.
    let mut statement = conn.prepare(
        "SELECT destination, alias FROM hosts
         WHERE CASE WHEN json_valid(credentials_json) THEN
             json_extract(credentials_json, '$.claude.token_credential') = ?1
             OR json_extract(credentials_json, '$.codex.token_credential') = ?1
             OR json_extract(credentials_json, '$.github_token_credential') = ?1
         END",
    )?;
    let mut hosts = statement
        .query_map([name], |row| {
            let destination: Option<String> = row.get(0)?;
            let alias: Option<String> = row.get(1)?;
            Ok(crate::aggregate::host_display_name(
                HostKind::Ssh,
                destination.as_deref(),
                alias.as_deref(),
                None,
            ))
        })?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    hosts.sort();
    Ok(Users { recipes, hosts })
}

/// Admit one consumer's selections: every named credential must exist with
/// the kind its slot needs. Returns the fixed refusal for the first problem
/// (the GitHub token, then the endpoints' tokens), or `None` when all resolve.
///
/// Shared by recipe saves and ordinary SSH host credential saves, and called
/// inside the caller's own write transaction: a separate catalog preflight
/// would race a deletion on another connection, since [`HelmStore::delete_credential`]
/// checks [`users`] only for references already committed.
pub(crate) fn check_references(
    conn: &rusqlite::Connection,
    claude: Option<&StoredEndpoint>,
    codex: Option<&StoredEndpoint>,
    github_token_credential: Option<&str>,
) -> rusqlite::Result<Option<&'static str>> {
    if let Some(name) = github_token_credential
        && !has_kind(conn, name, CredentialKind::GithubToken)?
    {
        return Ok(Some(
            "select an existing GitHub token in Settings → Credentials",
        ));
    }
    for endpoint in [claude, codex].into_iter().flatten() {
        if let Some(name) = &endpoint.token_credential
            && !has_kind(conn, name, CredentialKind::EndpointToken)?
        {
            return Ok(Some(
                "select an existing API endpoint token in Settings → Credentials",
            ));
        }
    }
    Ok(None)
}

/// An ordinary SSH host's own credential choices: the JSON in
/// `hosts.credentials_json`, names only, never values.
///
/// Deliberately the same field names and endpoint type as a recipe's stored
/// selections (`environment::recipes::Recipe`), so [`users`] reads both with
/// one set of JSON paths. This is the column's one schema: credential
/// delivery decodes the column through it too and converts the result into
/// its bindings, so a change here reaches every reader. A NULL column and an
/// all-`None` value mean the same thing; writers store the former
/// ([`Self::is_empty`]).
///
/// Rows are written only through [`Self::saved`], so a stored value has passed
/// the shared selection checks. Decoding ignores unknown fields, so a newer
/// helm's additions do not make an older one's read fail.
#[derive(Clone, Default, Deserialize, Serialize)]
pub(crate) struct StoredHostCredentials {
    pub(crate) claude: Option<StoredEndpoint>,
    pub(crate) codex: Option<StoredEndpoint>,
    pub(crate) github_token_credential: Option<String>,
}

impl StoredHostCredentials {
    /// Validate a save's shape without touching the catalog: the shared proto
    /// check recipes run, then the full URL parse recipes store through. The
    /// caller checks that the named entries exist ([`Self::check_references`])
    /// inside its write transaction.
    pub(crate) fn saved(save: SaveHostCredentials) -> Result<Self, String> {
        farhelm_proto::credentials::check_credential_selections(
            save.claude.as_ref(),
            save.codex.as_ref(),
            save.github_token_credential.as_deref(),
        )?;
        let claude =
            resolve_endpoint(save.claude).map_err(|reason| format!("Claude Code: {reason}"))?;
        let codex = resolve_endpoint(save.codex).map_err(|reason| format!("Codex: {reason}"))?;
        Ok(Self {
            claude,
            codex,
            github_token_credential: save.github_token_credential,
        })
    }

    /// Whether nothing is selected: the state a NULL column stands for.
    pub(crate) fn is_empty(&self) -> bool {
        self.claude.is_none() && self.codex.is_none() && self.github_token_credential.is_none()
    }

    /// [`check_references`] for these choices.
    pub(crate) fn check_references(
        &self,
        conn: &rusqlite::Connection,
    ) -> rusqlite::Result<Option<&'static str>> {
        check_references(
            conn,
            self.claude.as_ref(),
            self.codex.as_ref(),
            self.github_token_credential.as_deref(),
        )
    }

    /// The secret-free read shape, as a host view carries it.
    pub(crate) fn view(&self) -> HostCredentialsView {
        let endpoint = |endpoint: &Option<StoredEndpoint>| {
            endpoint.as_ref().map(|endpoint| EndpointView {
                base_url: endpoint.base_url.clone(),
                token_credential: endpoint.token_credential.clone(),
            })
        };
        HostCredentialsView {
            claude: endpoint(&self.claude),
            codex: endpoint(&self.codex),
            github_token_credential: self.github_token_credential.clone(),
        }
    }
}

/// Saving a recipe checks identity and kind without loading secret values.
pub(crate) fn has_kind(
    conn: &rusqlite::Connection,
    name: &str,
    kind: CredentialKind,
) -> rusqlite::Result<bool> {
    let kind = serde_json::to_string(&kind).map_err(|_| rusqlite::Error::InvalidQuery)?;
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM credentials WHERE name = ?1 AND kind = ?2)",
        params![name, kind],
        |row| row.get(0),
    )
}

/// Resolve a value, revision and creation identity together for host delivery. Callers
/// keep the result transient and non-Debug/non-Serialize; reading the revision
/// separately could record a newer value as delivered when only the old one was.
pub(crate) fn secret(
    conn: &rusqlite::Connection,
    name: &str,
    kind: CredentialKind,
) -> rusqlite::Result<Option<(String, u64, String)>> {
    let kind = serde_json::to_string(&kind).map_err(|_| rusqlite::Error::InvalidQuery)?;
    conn.query_row(
        "SELECT secret, revision, incarnation FROM credentials WHERE name = ?1 AND kind = ?2",
        params![name, kind],
        |row| {
            Ok((
                row.get(0)?,
                u64::try_from(row.get::<_, i64>(1)?).map_err(|_| rusqlite::Error::InvalidQuery)?,
                row.get(2)?,
            ))
        },
    )
    .optional()
}

/// Catalog reads return metadata only, including after a failed replacement.
pub(crate) async fn list(State(state): State<Arc<AppState>>) -> Response {
    match state.store.credentials().await {
        Ok(rows) => Json(rows).into_response(),
        Err(reason) => reason.response(),
    }
}

/// Reject malformed bodies without serde's diagnostic, which may quote secrets.
pub(crate) async fn create(
    State(state): State<Arc<AppState>>,
    body: Result<Json<CreateCredential>, JsonRejection>,
) -> Response {
    let Ok(Json(create)) = body else {
        return Refusal::Invalid("could not read the credential request").response();
    };
    match state.store.create_credential(create).await {
        Ok(row) => {
            state.manager.events().bump();
            (StatusCode::CREATED, Json(row)).into_response()
        }
        Err(reason) => reason.response(),
    }
}

/// A replacement changes only its fixed identity's secret and revision.
///
/// A nonblank replacement is delivered to the hosts using it before the reply,
/// which comes within the helm's host reply bound
/// (`crate::sessions::HOST_REPLY_BOUND`) counted from this handler's start:
/// hosts not reached by then are reported as not delivered while their
/// delivery carries on (see `CredentialDelivery::push_with_manager`).
pub(crate) async fn save(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
    body: Result<Json<SaveCredential>, JsonRejection>,
) -> Response {
    // Counted before the commit, so the catalog write's time comes out of the
    // wait for hosts rather than adding to it. That keeps the reply within the
    // bound only while the commit itself takes less than the bound: nothing
    // bounds the commit.
    let reply_by = tokio::time::Instant::now() + crate::sessions::HOST_REPLY_BOUND;
    let Ok(Json(save)) = body else {
        return Refusal::Invalid("could not read the credential request").response();
    };
    let replaced = save
        .secret
        .as_deref()
        .is_some_and(|secret| !secret.trim().is_empty());
    // A disconnected Settings client cannot leave a committed replacement
    // without its corresponding push. The helm owns both phases together.
    crate::run_owned(async move {
        match state.store.save_credential(name, save).await {
            Ok(row) => {
                state.manager.events().bump();
                let delivery_failures = if replaced {
                    state
                        .tensorlake
                        .credential_delivery()
                        .push_with_manager(
                            &row.name,
                            reply_by,
                            state.manager.events(),
                            Some(Arc::clone(&state.manager)),
                        )
                        .await
                } else {
                    Vec::new()
                };
                Json(farhelm_proto::credentials::SavedCredential {
                    credential: row,
                    delivery_failures,
                })
                .into_response()
            }
            Err(reason) => reason.response(),
        }
    })
    .await
}

/// Deletion never needs to select, deserialize or return the saved value.
pub(crate) async fn delete(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
) -> Response {
    match state.store.delete_credential(name).await {
        Ok(()) => {
            state.manager.events().bump();
            Json(serde_json::json!({})).into_response()
        }
        Err(reason) => reason.response(),
    }
}

#[cfg(test)]
#[path = "credentials_tests.rs"]
mod tests;
