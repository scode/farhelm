//! Container coordinates are durable before the first create is sent.
//!
//! The host row owns cleanup even when creation has an unanswered outcome.
//! Its place is a foreign key to an ordinary host, whose editable endpoint
//! stays authoritative for every later attempt.

use super::*;
use crate::access::ContainerUser;

/// Ordinary hosts claim the machine and account that own their Podman store.
/// This claim survives a helm restart, even for a place without a supervisor.
pub(super) const PLACE_CLAIMS_SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS podman_place_claims (
        host_id INTEGER PRIMARY KEY REFERENCES hosts(id) ON DELETE CASCADE,
        machine_id TEXT NOT NULL,
        uid INTEGER NOT NULL CHECK (uid BETWEEN 0 AND 4294967295),
        UNIQUE (machine_id, uid)
    ) STRICT;";

/// The endpoint identity is private. It identifies the account whose
/// rootless Podman store a command can see, independent of its Farhelm install.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct PodmanPlaceIdentity {
    pub(crate) machine_id: String,
    pub(crate) uid: u32,
}

impl PodmanPlaceIdentity {
    /// Accept only a complete, initialized Linux machine ID. Canonicalizing
    /// here keeps uniqueness, persisted bindings and command guards aligned.
    pub(crate) fn from_parts(machine: &str, uid: u32) -> Option<Self> {
        (machine.len() == 32
            && machine.bytes().all(|byte| byte.is_ascii_hexdigit())
            && machine.bytes().any(|byte| byte != b'0'))
        .then(|| Self {
            machine_id: machine.to_ascii_lowercase(),
            uid,
        })
    }
}

impl std::fmt::Debug for PodmanPlaceIdentity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PodmanPlaceIdentity")
            .finish_non_exhaustive()
    }
}

/// Admission for new work. Runtime observations for an existing container
/// still need a usable command route when the place claim refuses new work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PlaceClaim {
    Owned {
        displaced: Option<HostId>,
    },
    Twin {
        owner: HostId,
        name: String,
    },
    Changed,
    /// The helm refused this entry's supervisor connection. Even an
    /// unclaimed place is off limits for new work.
    Refused,
}

/// A provisional Podman collision can still turn into ownership. A refusal
/// on the entry's own supervisor connection has ruled out that possibility.
enum ClaimMode {
    Provisional,
    SettleTwin,
    ReleaseOnly,
}

/// Read the endpoint currently owned by this registry entry, when it has
/// established a claim. The caller chooses its transaction boundary.
fn read_place_identity(
    conn: &Connection,
    host: HostId,
) -> rusqlite::Result<Option<PodmanPlaceIdentity>> {
    conn.query_row(
        "SELECT machine_id, uid FROM podman_place_claims WHERE host_id = ?1",
        [host],
        |row| {
            Ok(PodmanPlaceIdentity {
                machine_id: row.get(0)?,
                uid: row.get(1)?,
            })
        },
    )
    .optional()
}

/// Verify a probe's exact place ownership inside the transaction that will
/// record a new reference, or before serving a cached admission. An SSH
/// mode edit invalidates old observations even if the same account reclaims it.
pub(crate) fn has_podman_place_claim(
    conn: &Connection,
    row: &HostRow,
    identity: &PodmanPlaceIdentity,
) -> anyhow::Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(
            SELECT 1 FROM podman_place_claims AS claim JOIN hosts AS host ON host.id = claim.host_id
            WHERE host.id = ?1 AND host.entry_uuid = ?2 AND host.destination IS ?3
              AND claim.machine_id = ?4 AND claim.uid = ?5
              AND host.tailscale IS ?6
        )",
        rusqlite::params![
            row.id,
            row.entry_uuid,
            row.destination,
            identity.machine_id,
            identity.uid,
            row.tailscale,
        ],
        |row| row.get(0),
    )?)
}

/// The container's immutable place and login identity, with its observed ID.
/// A reserved name remains available for cleanup before an ID is observed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PodmanBinding {
    pub name: String,
    pub recipe: String,
    pub place_host: HostId,
    pub container_id: Option<String>,
    /// Pending registration precedes preparation, so the image's account is
    /// unknown until observation. All login fields become durable together
    /// with pending-send/install facts, before run or canonical ID admission.
    pub login: Option<PodmanLogin>,
    pub pending_create_at: Option<i64>,
    /// The machine and account authorized before create. Older already-sent
    /// bindings lack this evidence and keep their previous cleanup behavior.
    pub(crate) place_identity: Option<PodmanPlaceIdentity>,
}

/// The account actually observed inside the selected image, never guessed
/// from a recipe's literal user selection. Stored nullable columns are all-or-none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PodmanLogin {
    pub user: String,
    pub home: String,
    pub uid: u32,
}

impl PodmanBinding {
    /// Exec needs the whole login identity because Podman does no login setup.
    pub(crate) fn login_user(&self) -> anyhow::Result<ContainerUser> {
        let login = self
            .login
            .as_ref()
            .context("the container's image account has not been observed")?;
        Ok(ContainerUser {
            name: login.user.clone(),
            home: login.home.clone(),
            uid: login.uid,
        })
    }
}

/// Registration facts chosen before any container-side work begins.
/// The provider must retain this name across the create and cleanup attempt.
pub struct NewPodmanHost {
    pub name: String,
    pub recipe: String,
    pub place_host: HostId,
    pub user: String,
    pub home: String,
    pub uid: u32,
}

/// Connection-defining facts frozen by a provisioning probe. Cache refreshes
/// and decorative edits do not invalidate a plan, but a different container or
/// installation does. The write checks these facts again in its own SQL.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PodmanInstallGuard {
    pub(crate) host: HostId,
    entry_uuid: String,
    binding: PodmanBinding,
    pub(crate) farhelm: Option<String>,
    pub(crate) state_dir: Option<String>,
}

impl PodmanInstallGuard {
    /// Freeze only admission facts. Aliases, appearance, permission grants and
    /// session-cache updates cannot change which installation was inspected.
    pub(crate) fn of(row: &HostRow) -> anyhow::Result<Self> {
        Ok(Self {
            host: row.id,
            entry_uuid: row.entry_uuid.clone(),
            binding: row
                .podman
                .clone()
                .context("the host has no container binding")?,
            farhelm: row.remote_farhelm.clone(),
            state_dir: row.remote_state_dir.clone(),
        })
    }
}

/// Append container storage without changing the host table's identity.
/// Historical version-only fixtures can already carry some of these columns.
pub(super) fn migrate(tx: &rusqlite::Transaction<'_>) -> anyhow::Result<()> {
    add_missing_host_columns(
        tx,
        &[
            ("environment_provider", "environment_provider TEXT"),
            ("place_host", "place_host INTEGER REFERENCES hosts(id)"),
            ("podman_container_id", "podman_container_id TEXT"),
            ("podman_user", "podman_user TEXT"),
            ("podman_home", "podman_home TEXT"),
            ("podman_uid", "podman_uid INTEGER"),
            (
                "podman_pending_create_at",
                "podman_pending_create_at INTEGER",
            ),
        ],
    )?;
    tx.execute_batch("CREATE INDEX IF NOT EXISTS hosts_place_host ON hosts(place_host);")?;
    Ok(())
}

/// No backfill can prove where a pre-upgrade container was created.
pub(super) fn migrate_container_place_identity(
    tx: &rusqlite::Transaction<'_>,
) -> anyhow::Result<()> {
    add_missing_host_columns(
        tx,
        &[
            ("podman_place_machine_id", "podman_place_machine_id TEXT"),
            (
                "podman_place_uid",
                "podman_place_uid INTEGER CHECK (podman_place_uid BETWEEN 0 AND 4294967295)",
            ),
        ],
    )
}

/// Validate recorded coordinates as input, including a hand-edited database.
/// Unknown provider spellings are refused by the shared kind decoder first.
#[allow(clippy::too_many_arguments)]
pub(super) fn decode_binding(
    kind: HostKind,
    name: Option<&str>,
    recipe: Option<&str>,
    place_host: Option<HostId>,
    container_id: Option<String>,
    user: Option<String>,
    home: Option<String>,
    uid: Option<u32>,
    pending_create_at: Option<i64>,
    place_identity: (Option<String>, Option<u32>),
    session_owned: bool,
    admitted: bool,
) -> anyhow::Result<Option<PodmanBinding>> {
    match kind {
        HostKind::Local | HostKind::Ssh | HostKind::Tensorlake => {
            anyhow::ensure!(
                place_host.is_none() && place_identity == (None, None),
                "an ordinary or Tensorlake host names a container place"
            );
            Ok(None)
        }
        HostKind::Podman => {
            anyhow::ensure!(session_owned, "a Podman environment must be session-owned");
            let binding = PodmanBinding {
                name: name.context("a Podman row has no environment name")?.into(),
                recipe: recipe.context("a Podman row has no recipe")?.into(),
                place_host: place_host.context("a Podman row has no place host")?,
                container_id,
                login: match (user, home, uid) {
                    (Some(user), Some(home), Some(uid)) => Some(PodmanLogin { user, home, uid }),
                    (None, None, None) => None,
                    _ => anyhow::bail!("a Podman row has only part of its login identity"),
                },
                pending_create_at,
                place_identity: match place_identity {
                    (Some(machine), Some(uid)) => Some(
                        PodmanPlaceIdentity::from_parts(&machine, uid)
                            .context("a Podman row has an invalid place identity")?,
                    ),
                    (None, None) => None,
                    _ => anyhow::bail!("a Podman row has only part of its place identity"),
                },
            };
            validate_name(&binding.name)?;
            if let Some(login) = &binding.login {
                validate_identity(&binding.name, &login.user, &login.home)?;
            }
            anyhow::ensure!(
                binding.login.is_some()
                    || (binding.container_id.is_none()
                        && binding.pending_create_at.is_none()
                        && !admitted),
                "a created or admitted container has no observed login identity"
            );
            if let Some(id) = &binding.container_id {
                validate_container_id(id)?;
            }
            Ok(Some(binding))
        }
    }
}

/// Restrict the persisted identity to the provider's reserved-name namespace.
/// Shell quoting still applies later, but validation catches corrupt state here.
fn validate_identity(name: &str, user: &str, home: &str) -> anyhow::Result<()> {
    validate_name(name)?;
    anyhow::ensure!(
        !user.is_empty() && user.len() <= 4096 && !user.contains(char::is_control),
        "invalid container login user"
    );
    anyhow::ensure!(
        home.starts_with('/') && !home.contains('\0') && !home.contains('\n'),
        "invalid container login home"
    );
    Ok(())
}

fn validate_name(name: &str) -> anyhow::Result<()> {
    anyhow::ensure!(
        name.starts_with("farhelm-sess-")
            && name.len() > "farhelm-sess-".len()
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_.-".contains(&byte)),
        "invalid reserved container name"
    );
    Ok(())
}

/// Podman's full lowercase ID pins a resource independently of a reused name.
fn validate_container_id(id: &str) -> anyhow::Result<()> {
    anyhow::ensure!(
        id.len() == 64
            && id
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        "Podman returned a noncanonical container ID"
    );
    Ok(())
}

/// Refuse endpoint loss in the same transaction as the removal or the change
/// of SSH mode. A destination edit has its own rule, since an address that was
/// confirmed to reach the same endpoint loses nothing
/// ([`HelmStore::update_confirmed_ssh_destination`]).
/// Every referring row counts, including an unresolved or stopped environment.
pub(super) fn refuse_referenced_place(conn: &Connection, host: HostId) -> anyhow::Result<()> {
    match referenced_place_reason(conn, host)? {
        Some(reason) => Err(HostStoreError::PlaceStillNeeded(reason).into()),
        None => Ok(()),
    }
}

/// Release an adopted entry's old claim in its adoption transaction.
/// Existing resources need the claim to keep using their original place.
pub(super) fn release_unused_place_claim(conn: &Connection, host: HostId) -> anyhow::Result<()> {
    if read_place_identity(conn, host)?.is_some() && referenced_place_reason(conn, host)?.is_none()
    {
        conn.execute("DELETE FROM podman_place_claims WHERE host_id = ?1", [host])?;
    }
    Ok(())
}

/// Inspect the same ownership facts for removal, uninstall, a change of SSH
/// mode, an address change and place-identity claims. Most of those show the
/// reason, so it says what to clean up and not which of them was refused. It is
/// whole sentences, like the other refusals of an address change
/// ([`HostStoreError::AddressNotConfirmed`]).
/// An unreadable recipe state is a store failure, so it cannot permit a claim.
pub(super) fn referenced_place_reason(
    conn: &Connection,
    host: HostId,
) -> anyhow::Result<Option<String>> {
    let containers = containers_on(conn, host)?;
    if !containers.is_empty() {
        let names: Vec<_> = containers.iter().map(|on| on.name.as_str()).collect();
        let containers = if names.len() == 1 {
            "a container"
        } else {
            "containers"
        };
        return Ok(Some(format!(
            "This host still has {containers} to delete first: {}.",
            names.join(", ")
        )));
    }
    let recipes = recipes_with_resources_on(conn, host)?;
    Ok((!recipes.is_empty()).then(|| {
        format!(
            "This host still has recipe images or build containers for {}. Clean them up first.",
            recipes.join(", ")
        )
    }))
}

/// Everything that needs a container host. Forgetting the host drops all of it,
/// so the user is shown the whole list and not just the first reason Remove
/// refuses for ([`referenced_place_reason`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PlaceReferences {
    /// In registration order.
    pub(crate) containers: Vec<ContainerOnPlace>,
    /// Names of the recipes with images or helpers there, sorted.
    pub(crate) recipes: Vec<String>,
}

impl PlaceReferences {
    pub(crate) fn is_empty(&self) -> bool {
        self.containers.is_empty() && self.recipes.is_empty()
    }
}

/// An environment row that names a container host as its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ContainerOnPlace {
    pub(crate) host: HostId,
    /// The exact resource name on the machine.
    pub(crate) name: String,
    /// What the hosts list calls it.
    pub(crate) label: String,
}

/// The environment rows on `host`, stopped and half-created ones included.
fn containers_on(conn: &Connection, host: HostId) -> anyhow::Result<Vec<ContainerOnPlace>> {
    let mut statement = conn.prepare(
        "SELECT id, tensorlake_sandbox, alias FROM hosts WHERE place_host = ?1 ORDER BY id",
    )?;
    let containers = statement
        .query_map([host], |row| {
            let name: String = row.get(1)?;
            let alias: Option<String> = row.get(2)?;
            Ok(ContainerOnPlace {
                host: row.get(0)?,
                label: alias.unwrap_or_else(|| name.clone()),
                name,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(containers)
}

/// The recipes that still own images or helpers on `host`.
fn recipes_with_resources_on(conn: &Connection, host: HostId) -> anyhow::Result<Vec<String>> {
    Ok(recipe_states(conn)?
        .into_iter()
        .filter(|(_, state)| {
            state
                .podman
                .get(&host)
                .is_some_and(crate::environment::recipes::PodmanRecipeState::needs_cleanup)
        })
        .map(|(name, _)| name)
        .collect())
}

/// Every recipe's build state, by name. One that cannot be read fails the whole
/// read, since it may own something on any host.
fn recipe_states(
    conn: &Connection,
) -> anyhow::Result<Vec<(String, crate::environment::recipes::RecipeState)>> {
    let mut statement =
        conn.prepare("SELECT name, state_json FROM tensorlake_recipes ORDER BY name")?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter()
        .map(|(name, json)| match serde_json::from_str(&json) {
            Ok(state) => Ok((name, state)),
            Err(_) => Err(anyhow::anyhow!(
                "could not read resource ownership for recipe {name}; this host was left unchanged"
            )),
        })
        .collect()
}

impl HelmStore {
    /// Everything that needs container host `host`, for a user who is asked to
    /// give it all up ([`Self::forget_container_host`]).
    pub(crate) async fn place_references(&self, host: HostId) -> anyhow::Result<PlaceReferences> {
        self.conn
            .call("container host references task panicked", move |conn| {
                Ok(PlaceReferences {
                    containers: containers_on(conn, host)?,
                    recipes: recipes_with_resources_on(conn, host)?,
                })
            })
            .await
    }

    /// Forget a container host whose machine cannot be cleaned up, with every
    /// container and recipe image recorded there (**Forget this host**,
    /// R-S6JK2). Nothing on the machine is touched, and nothing here claims that
    /// its containers are gone: a container's row otherwise leaves only with a
    /// [`crate::environment::Destroyed`] proof ([`Self::remove_host_row`]), and
    /// this takes none because there is none to be had.
    ///
    /// `shown` and `claim` are what the user agreed to. If the containers, the
    /// recipes, the entry or its recorded machine differ now, the transaction
    /// changes nothing. Full sync, as for any host removal: the grants of every
    /// deleted row must not come back after a power loss.
    pub(crate) async fn forget_container_host(
        &self,
        row: &HostRow,
        claim: Option<PodmanPlaceIdentity>,
        shown: PlaceReferences,
    ) -> anyhow::Result<()> {
        let host = row.id;
        let entry = row.entry_uuid.clone();
        self.conn
            .call_full_sync_if(
                true,
                "forget container host task panicked",
                move |conn: &mut Connection| {
                    let tx = conn
                        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                        .context("beginning to forget a container host")?;
                    let current = PlaceReferences {
                        containers: containers_on(&tx, host)?,
                        recipes: recipes_with_resources_on(&tx, host)?,
                    };
                    let same_entry: bool = tx.query_row(
                        "SELECT EXISTS(SELECT 1 FROM hosts WHERE id = ?1 AND entry_uuid = ?2)",
                        rusqlite::params![host, entry],
                        |row| row.get(0),
                    )?;
                    if !same_entry || current != shown || read_place_identity(&tx, host)? != claim {
                        return Err(HostStoreError::ForgetChanged.into());
                    }
                    tx.execute("DELETE FROM hosts WHERE place_host = ?1", [host])?;
                    for (name, mut state) in recipe_states(&tx)? {
                        if state.podman.remove(&host).is_some() {
                            tx.execute(
                                "UPDATE tensorlake_recipes SET state_json = ?2 WHERE name = ?1",
                                rusqlite::params![name, serde_json::to_string(&state)?],
                            )?;
                        }
                    }
                    super::delete_host(tx, host, super::RemovalPermit::None)
                },
            )
            .await
    }

    /// Settle a probe's claim only while the entry and its connection
    /// coordinates still identify the host the probe checked.
    /// A live supervisor identity must agree with its durable claim for a
    /// twin to take an unused place claim. A prior supervisor identity
    /// protects the incumbent unless its exact registry configuration has
    /// a live identity refusal. Checking references and transferring the
    /// claim are one write.
    pub(crate) async fn claim_podman_place(
        &self,
        row: &HostRow,
        identity: PodmanPlaceIdentity,
        verified_supervisor: Option<String>,
        refused_incumbent: Option<&HostRow>,
    ) -> anyhow::Result<Option<PlaceClaim>> {
        self.claim_podman_place_with_twin(
            row,
            identity,
            verified_supervisor,
            refused_incumbent,
            ClaimMode::SettleTwin,
        )
        .await
    }

    /// Try ownership first. A Twin leaves the old claim intact while the
    /// caller checks the incumbent's actor and settles the collision.
    pub(crate) async fn try_claim_podman_place(
        &self,
        row: &HostRow,
        identity: PodmanPlaceIdentity,
        verified_supervisor: Option<String>,
    ) -> anyhow::Result<Option<PlaceClaim>> {
        self.claim_podman_place_with_twin(
            row,
            identity,
            verified_supervisor,
            None,
            ClaimMode::Provisional,
        )
        .await
    }

    /// A duplicate hello leaves first contact unrecorded. A successful
    /// Podman check can still show that this entry moved, but it cannot
    /// make the entry the owner of the place it found.
    pub(crate) async fn release_refused_podman_place(
        &self,
        row: &HostRow,
        identity: PodmanPlaceIdentity,
    ) -> anyhow::Result<Option<PlaceClaim>> {
        self.claim_podman_place_with_twin(row, identity, None, None, ClaimMode::ReleaseOnly)
            .await
    }

    /// A settled refusal can release the old unreferenced claim.
    /// Without a recorded Farhelm identity, a move at the saved SSH address
    /// is the only signal that container choices belong to another machine
    /// or account. An explicit address edit already released the old claim.
    async fn claim_podman_place_with_twin(
        &self,
        row: &HostRow,
        identity: PodmanPlaceIdentity,
        verified_supervisor: Option<String>,
        refused_incumbent: Option<&HostRow>,
        mode: ClaimMode,
    ) -> anyhow::Result<Option<PlaceClaim>> {
        let host = row.id;
        let entry = row.entry_uuid.clone();
        let dialed_as = DialedAs::of(row);
        let refused_incumbent = refused_incumbent.cloned();
        let reset = self.environment_history_reset.clone();
        let ssh_place = row.kind.can_host_environments() && row.kind.is_remote();
        self.conn.call("container place claim task panicked", move |conn| {
            // SQLite requires choosing the sync level before BEGIN. The
            // connection mutex excludes other claim and identity writers
            // through commit, including first contact after the probe began.
            let previous_moved = read_place_identity(conn, host)?
                .is_some_and(|previous| previous != identity);
            let revoke = previous_moved && ssh_place && conn.query_row(
                "SELECT host_identity IS NULL FROM hosts WHERE id = ?1", [host],
                |row| row.get::<_, bool>(0),
            )?;
            let claim = |conn: &mut Connection| -> anyhow::Result<_> {
                let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                let owns_supervisor: Option<bool> = tx.query_row(
                    "SELECT host_identity IS NOT NULL AND host_identity IS ?4 FROM hosts
                     WHERE id = ?1 AND entry_uuid = ?2 AND destination IS ?3
                       AND remote_farhelm IS ?5 AND remote_state_dir IS ?6
                       AND tailscale IS ?7 AND tensorlake_sandbox IS NULL AND environment_provider IS NULL",
                    rusqlite::params![host, entry, dialed_as.destination, verified_supervisor,
                        dialed_as.remote_farhelm, dialed_as.remote_state_dir, dialed_as.tailscale],
                    |row| row.get(0),
                ).optional()?;
                let Some(owns_supervisor) = owns_supervisor else {
                    return Ok(None);
                };
                let referenced = previous_moved && referenced_place_reason(&tx, host)?.is_some();
                // Only a committed replacement or release revokes anything.
                // A provisional twin keeps the old claim and all its choices.
                let commit = |tx: rusqlite::Transaction<'_>| -> anyhow::Result<()> {
                    if revoke {
                        park_container_templates(&tx, host)?;
                        environment_history::forget_container_host(&tx, host)?;
                    }
                    tx.commit()?;
                    if revoke {
                        reset.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                    Ok(())
                };
                let release = |tx: rusqlite::Transaction<'_>| -> anyhow::Result<()> {
                    tx.execute("DELETE FROM podman_place_claims WHERE host_id = ?1", [host])?;
                    commit(tx)
                };
                if let ClaimMode::ReleaseOnly = mode {
                    // First contact can win the race with this check. Only
                    // release if the entry still has no recorded identity.
                    if revoke && !referenced {
                        release(tx)?;
                    }
                    return Ok(Some(PlaceClaim::Refused));
                }
                if referenced {
                    return Ok(Some(PlaceClaim::Changed));
                }
                let twin = tx.query_row(
                    "SELECT host.id, host.kind, host.destination, host.alias,
                            host.entry_uuid, host.remote_farhelm, host.remote_state_dir, host.host_identity, host.tailscale
                     FROM podman_place_claims AS claim JOIN hosts AS host ON host.id = claim.host_id
                     WHERE claim.machine_id = ?1 AND claim.uid = ?2 AND claim.host_id != ?3",
                    rusqlite::params![identity.machine_id, identity.uid, host],
                    |row| Ok((row.get::<_, HostId>(0)?, row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, String>(4)?, DialedAs {
                            destination: row.get(2)?,
                            remote_farhelm: row.get(5)?,
                            remote_state_dir: row.get(6)?,
                            tailscale: row.get(8)?,
                        }, row.get::<_, Option<String>>(7)?)),
                ).optional()?;
                let displaced = if let Some((owner, kind, alias, entry, dialed_as, supervisor)) = twin {
                    let refused = refused_incumbent.as_ref().is_some_and(|row| {
                        row.id == owner && row.entry_uuid == entry && row.host_identity == supervisor
                            && DialedAs::of(row) == dialed_as
                    });
                    if !owns_supervisor || (supervisor.is_some() && !refused)
                        || referenced_place_reason(&tx, owner)?.is_some()
                    {
                        let kind = HostKind::from_columns(&kind, None, None)?;
                        let name = host_display_name(kind, dialed_as.destination.as_deref(), alias.as_deref(), None);
                        // Once the check finds this entry on a different place,
                        // its old unused claim should no longer exclude that place.
                        if matches!(mode, ClaimMode::SettleTwin) && previous_moved {
                            release(tx)?;
                        }
                        return Ok(Some(PlaceClaim::Twin { owner, name }));
                    }
                    tx.execute("DELETE FROM podman_place_claims WHERE host_id = ?1", [owner])?;
                    Some(owner)
                } else {
                    None
                };
                tx.execute(
                    "INSERT INTO podman_place_claims (host_id, machine_id, uid) VALUES (?1, ?2, ?3)
                     ON CONFLICT(host_id) DO UPDATE SET machine_id = excluded.machine_id, uid = excluded.uid",
                    rusqlite::params![host, identity.machine_id, identity.uid],
                )?;
                commit(tx)?;
                Ok(Some(PlaceClaim::Owned { displaced }))
            };
            if revoke {
                farhelm_common::db::with_full_sync(conn, claim)
            } else {
                claim(conn)
            }
        }).await
    }

    /// A cached successful probe is only an observation. An explicit
    /// destination edit can release its ownership before the cache expires.
    pub(crate) async fn owns_podman_place(
        &self,
        row: HostRow,
        identity: PodmanPlaceIdentity,
    ) -> anyhow::Result<bool> {
        self.conn
            .call("verify container place claim task panicked", move |conn| {
                has_podman_place_claim(conn, &row, &identity)
            })
            .await
    }

    /// Recipe images and helpers use the durable claim on their place.
    /// References block replacement of that claim until cleanup finishes.
    /// Artifacts left before the first successful probe may lack a claim.
    pub(crate) async fn podman_place_identity(
        &self,
        host: HostId,
    ) -> anyhow::Result<Option<PodmanPlaceIdentity>> {
        self.conn
            .call("read container place claim task panicked", move |conn| {
                Ok(read_place_identity(conn, host)?)
            })
            .await
    }

    /// Freeze the installation and Podman endpoint selected for this exact
    /// send. The first send needs the entry's current claim. A retry keeps
    /// the original endpoint even if the active claim changes or is missing.
    pub(crate) async fn set_podman_prepared_create(
        &self,
        expected: PodmanInstallGuard,
        sent: i64,
        facts: &crate::environment::recipes::PreparedInstallFacts,
        login: &ContainerUser,
        place_identity: Option<&PodmanPlaceIdentity>,
    ) -> anyhow::Result<bool> {
        validate_identity(&expected.binding.name, &login.name, &login.home)?;
        let json = serde_json::to_string(facts)?;
        let login = login.clone();
        let binding = expected.binding;
        let old = binding.login;
        let previous = binding.place_identity;
        let new = place_identity.cloned();
        if previous.is_some() || binding.pending_create_at.is_some() {
            anyhow::ensure!(
                previous == new,
                "the recorded container place identity changed"
            );
        } else {
            anyhow::ensure!(new.is_some(), "a new container needs a verified place");
        }
        self.conn.call("record prepared container create task panicked", move |conn| {
            Ok(conn.execute("UPDATE hosts SET podman_pending_create_at = ?2, tensorlake_prepared_install_json = ?3,
                    podman_user = ?4, podman_home = ?5, podman_uid = ?6,
                    podman_place_machine_id = ?15, podman_place_uid = ?16
                WHERE id = ?1 AND entry_uuid = ?7 AND environment_provider = 'podman' AND podman_container_id IS NULL
                  AND remote_farhelm IS NULL AND remote_state_dir IS NULL AND tensorlake_sandbox = ?8
                  AND place_host = ?9 AND tensorlake_recipe = ?10 AND podman_pending_create_at IS ?11
                  AND podman_user IS ?12 AND podman_home IS ?13 AND podman_uid IS ?14
                  AND podman_place_machine_id IS ?17 AND podman_place_uid IS ?18
                  AND (?15 IS NULL OR ?17 IS NOT NULL OR EXISTS (
                      SELECT 1 FROM podman_place_claims AS claim
                      WHERE claim.host_id = ?9 AND claim.machine_id = ?15 AND claim.uid = ?16
                  ))",
                rusqlite::params![expected.host, sent, json, login.name, login.home, login.uid, expected.entry_uuid,
                    binding.name, binding.place_host, binding.recipe, binding.pending_create_at,
                    old.as_ref().map(|login| &login.user), old.as_ref().map(|login| &login.home), old.as_ref().map(|login| login.uid),
                    new.as_ref().map(|identity| &identity.machine_id), new.as_ref().map(|identity| identity.uid),
                    previous.as_ref().map(|identity| &identity.machine_id), previous.as_ref().map(|identity| identity.uid)])? == 1)
        }).await
    }

    /// Recovery reads the created container's own selected installation,
    /// never the recipe's newer prepared image. Admission clears this record.
    pub(crate) async fn podman_prepared_install(
        &self,
        host: HostId,
    ) -> anyhow::Result<Option<crate::environment::recipes::PreparedInstallFacts>> {
        self.conn.call("read prepared container create task panicked", move |conn| {
            let json: Option<String> = conn.query_row(
                "SELECT tensorlake_prepared_install_json FROM hosts WHERE id = ?1 AND environment_provider = 'podman'",
                [host], |row| row.get(0)).optional()?.flatten();
            json.map(|json| serde_json::from_str(&json).map_err(|_| anyhow::anyhow!("this container has unreadable prepared installation facts"))).transpose()
        }).await
    }

    /// Admit only the same container and install coordinates the provisioning
    /// phase inspected. A changed row must be probed again before publishing.
    /// Other install paths select another supervisor, so they clear who
    /// manages the host (R-F3K7T).
    pub(crate) async fn admit_podman_install(
        &self,
        expected: PodmanInstallGuard,
        farhelm: &str,
        state_dir: &str,
    ) -> anyhow::Result<bool> {
        require_storable_remote_paths(Some(farhelm), Some(state_dir))
            .map_err(anyhow::Error::new)?;
        let binding = expected.binding;
        anyhow::ensure!(
            binding.container_id.is_some(),
            "the container create has no confirmed identity"
        );
        let login = binding
            .login
            .context("the container has no observed login identity")?;
        let farhelm = farhelm.to_string();
        let state_dir = state_dir.to_string();
        self.conn.call("admit container install task panicked", move |conn| {
            Ok(conn.execute(
                "UPDATE hosts SET remote_farhelm = ?1, remote_state_dir = ?2, tensorlake_prepared_install_json = NULL,
                   managed_by = CASE WHEN remote_farhelm IS NOT ?1 OR remote_state_dir IS NOT ?2
                       THEN NULL ELSE managed_by END
                 WHERE id = ?3 AND entry_uuid = ?4 AND environment_provider = 'podman'
                   AND session_owned = 1 AND tensorlake_sandbox = ?5
                   AND place_host = ?6 AND podman_container_id IS ?7
                   AND podman_user = ?8 AND podman_home = ?9 AND podman_uid = ?10
                   AND remote_farhelm IS ?11 AND remote_state_dir IS ?12
                   AND tensorlake_recipe = ?13 AND podman_pending_create_at IS ?14",
                rusqlite::params![farhelm, state_dir, expected.host, expected.entry_uuid,
                    binding.name, binding.place_host, binding.container_id, login.user,
                    login.home, login.uid, expected.farhelm, expected.state_dir,
                    binding.recipe, binding.pending_create_at],
            )? == 1)
        }).await
    }

    /// Complete-coordinate fixtures preserve the existing registration seam.
    /// Production registers pending ownership before observing an image login.
    #[cfg(test)]
    pub(crate) async fn register_session_container(
        &self,
        new: NewPodmanHost,
    ) -> anyhow::Result<HostId> {
        validate_identity(&new.name, &new.user, &new.home)?;
        self.register_container(
            new.name,
            new.recipe,
            new.place_host,
            Some(PodmanLogin {
                user: new.user,
                home: new.home,
                uid: new.uid,
            }),
            None,
        )
        .await
    }

    /// Launch progress owns a host row before preparation observes a custom
    /// image's account. An approved place must still own the claim in the
    /// transaction that takes this new reference to it.
    pub(crate) async fn register_pending_session_container(
        &self,
        name: String,
        recipe: String,
        place: HostId,
        approved_place: Option<PodmanPlaceIdentity>,
    ) -> anyhow::Result<HostId> {
        self.register_container(name, recipe, place, None, approved_place)
            .await
    }

    async fn register_container(
        &self,
        name: String,
        recipe: String,
        place: HostId,
        login: Option<PodmanLogin>,
        approved_place: Option<PodmanPlaceIdentity>,
    ) -> anyhow::Result<HostId> {
        validate_name(&name)?;
        anyhow::ensure!(!recipe.is_empty(), "a container requires a recipe");
        self.conn.call("register container task panicked", move |conn| {
            let tx = conn.transaction()?;
            if let Some(approved) = approved_place
                && read_place_identity(&tx, place)?.as_ref() != Some(&approved)
            {
                return Err(crate::SupervisorError::helm(
                    farhelm_proto::ErrorKind::Unavailable,
                    "the approved container host's identity changed before launch; nothing was started".to_string(),
                ).into());
            }
            let (kind, environment_name, provider): (String, Option<String>, Option<String>) = tx.query_row(
                "SELECT kind, tensorlake_sandbox, environment_provider FROM hosts WHERE id = ?1",
                [place], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            ).context("reading the container place")?;
            anyhow::ensure!(HostKind::from_columns(&kind, environment_name.as_deref(), provider.as_deref())?.can_host_environments(),
                "only a local or ordinary SSH host can hold containers");
            let destination = format!("podman:{name}");
            new_entry_conflict(&tx, &destination, &NewHostEntry::new(None)?)?;
            tx.execute(
                "INSERT INTO hosts (kind, destination, entry_uuid, yolo_without_asking,
                 tensorlake_sandbox, tensorlake_recipe, session_owned, environment_provider,
                 place_host, podman_user, podman_home, podman_uid)
                 VALUES ('ssh', ?1, ?2, 1, ?3, ?4, 1, 'podman', ?5, ?6, ?7, ?8)",
                rusqlite::params![destination, uuid::Uuid::new_v4().to_string(), name, recipe,
                    place, login.as_ref().map(|login| &login.user), login.as_ref().map(|login| &login.home), login.as_ref().map(|login| login.uid)],
            )?;
            let host = tx.last_insert_rowid();
            tx.commit()?;
            Ok(host)
        }).await
    }

    /// Persist an unanswered create before the provider sends it. Clearing the
    /// marker requires a definite refusal or a settled provider observation.
    /// Production writes selected facts/login in the same transaction instead.
    #[cfg(test)]
    pub(crate) async fn set_podman_pending_create(
        &self,
        host: HostId,
        sent: Option<i64>,
    ) -> anyhow::Result<bool> {
        self.conn.call("record pending container create task panicked", move |conn| {
            Ok(conn.execute("UPDATE hosts SET podman_pending_create_at = ?2 WHERE id = ?1 AND environment_provider = 'podman'
                AND (?2 IS NULL OR (podman_user IS NOT NULL AND podman_home IS NOT NULL AND podman_uid IS NOT NULL))",
                rusqlite::params![host, sent])? == 1)
        }).await
    }

    /// Record the canonical ID once create or an ownership-checked lookup
    /// observes it. Repeated observations must agree with the original ID.
    pub(crate) async fn set_podman_container_id(
        &self,
        host: HostId,
        id: &str,
    ) -> anyhow::Result<bool> {
        validate_container_id(id)?;
        let id = id.to_owned();
        self.conn
            .call("record container ID task panicked", move |conn| {
                Ok(conn.execute(
                    "UPDATE hosts SET podman_container_id = ?2, podman_pending_create_at = NULL
                 WHERE id = ?1 AND environment_provider = 'podman'
                 AND podman_user IS NOT NULL AND podman_home IS NOT NULL AND podman_uid IS NOT NULL
                 AND (podman_container_id IS NULL OR podman_container_id = ?2)",
                    rusqlite::params![host, id],
                )? == 1)
            })
            .await
    }

    /// Clear only the send whose completed refusal and absence the provider
    /// just confirmed. Selected image/login facts remain available, but no
    /// possible resource is owned by this send anymore. A replaced row or a
    /// newer create cannot be settled by an earlier command's result.
    pub(crate) async fn clear_refused_podman_create(
        &self,
        expected: PodmanInstallGuard,
        sent: i64,
    ) -> anyhow::Result<bool> {
        let binding = expected.binding;
        self.conn
            .call(
                "settle refused container create task panicked",
                move |conn| {
                    Ok(conn.execute(
                        "UPDATE hosts SET podman_pending_create_at = NULL
                WHERE id = ?1 AND entry_uuid = ?2 AND environment_provider = 'podman'
                  AND tensorlake_sandbox = ?3 AND place_host = ?4 AND tensorlake_recipe = ?5
                  AND podman_container_id IS NULL AND podman_pending_create_at = ?6
                  AND remote_farhelm IS NULL AND remote_state_dir IS NULL",
                        rusqlite::params![
                            expected.host,
                            expected.entry_uuid,
                            binding.name,
                            binding.place_host,
                            binding.recipe,
                            sent
                        ],
                    )? == 1)
                },
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment::recipes::PodmanRecipeState;

    /// A place without a supervisor can be first to claim an endpoint. When
    /// an ordinary supervisor later identifies its entry, give that entry
    /// the place claim only if there are no containers or artifacts to keep.
    /// A new twin refusal frees the previous place only while it is unused.
    ///
    /// A retired image, a builder, a preparer and a pending container are each
    /// checked while nothing else keeps the claim. If one stopped counting, its
    /// place could move to another account, and cleanup would never find what
    /// is left in the old account's store. That every other recorded artifact
    /// counts too is what `every_owned_podman_resource_blocks_recipe_removal`
    /// checks.
    #[farhelm_testtrace::test]
    async fn podman_place_claim_follows_the_supervisor_only_when_unused() {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let first = store
            .add_ssh_host("place-first.test", None, None)
            .await
            .unwrap();
        let second = store
            .add_ssh_host("place-second.test", None, None)
            .await
            .unwrap();
        let rows = store.list_hosts().await.unwrap();
        let first = rows.iter().find(|row| row.id == first).unwrap();
        let second = rows.iter().find(|row| row.id == second).unwrap();
        let endpoint = |uid| PodmanPlaceIdentity {
            machine_id: "1".repeat(32),
            uid,
        };
        assert_eq!(
            store
                .claim_podman_place(first, endpoint(1000), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None }),
        );
        assert_eq!(
            store
                .claim_podman_place(second, endpoint(1000), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Twin {
                owner: first.id,
                name: "place-first.test".into()
            }),
        );
        store
            .record_first_contact(second.id, &DialedAs::of(second), "supervisor-install")
            .await
            .unwrap();
        assert_eq!(
            store
                .claim_podman_place(
                    second,
                    endpoint(1000),
                    Some("supervisor-install".into()),
                    None
                )
                .await
                .unwrap(),
            Some(PlaceClaim::Owned {
                displaced: Some(first.id)
            }),
        );
        assert_eq!(
            store
                .claim_podman_place(first, endpoint(1000), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Twin {
                owner: second.id,
                name: "place-second.test".into()
            }),
        );
        assert_eq!(
            store
                .claim_podman_place(first, endpoint(1001), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None }),
            "a different account keeps a separate rootless store"
        );
        assert!(matches!(
            store.claim_podman_place(first, endpoint(1000), None, None).await.unwrap(),
            Some(PlaceClaim::Twin { owner, .. }) if owner == second.id
        ));
        assert_eq!(store.podman_place_identity(first.id).await.unwrap(), None);
        assert_eq!(
            store.podman_place_identity(second.id).await.unwrap(),
            Some(endpoint(1000))
        );
        assert_eq!(
            store
                .claim_podman_place(first, endpoint(1001), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None }),
        );
        // Another launch can register a pending container while the caller
        // checks the twin's supervisor. Keep the original claim until then.
        assert!(matches!(
            store.try_claim_podman_place(first, endpoint(1000), None).await.unwrap(),
            Some(PlaceClaim::Twin { owner, .. }) if owner == second.id
        ));
        assert_eq!(
            store.podman_place_identity(first.id).await.unwrap(),
            Some(endpoint(1001))
        );
        crate::environment::recipes::tests_support::create(&store, "dev").await;
        for (artifact, owned) in [
            (
                "a retired image",
                PodmanRecipeState {
                    retired_images: vec!["retired-image".into()],
                    ..Default::default()
                },
            ),
            (
                "a builder",
                PodmanRecipeState {
                    builder_container_id: Some("builder".into()),
                    ..Default::default()
                },
            ),
            (
                "a preparer",
                PodmanRecipeState {
                    preparer_container_id: Some("preparer".into()),
                    ..Default::default()
                },
            ),
        ] {
            let place = first.id;
            store
                .update_recipe_place_state("dev", first, None, move |_, state| {
                    state.podman.insert(place, owned);
                })
                .await
                .unwrap()
                .expect("premise: the recipe exists");
            assert_eq!(
                store
                    .claim_podman_place(first, endpoint(1000), None, None)
                    .await
                    .unwrap(),
                Some(PlaceClaim::Changed),
                "{artifact} keeps the place on its account"
            );
            assert_eq!(
                store
                    .claim_podman_place(
                        second,
                        endpoint(1001),
                        Some("supervisor-install".into()),
                        None
                    )
                    .await
                    .unwrap(),
                Some(PlaceClaim::Twin {
                    owner: first.id,
                    name: "place-first.test".into()
                }),
                "{artifact} keeps the account with its place"
            );
            store
                .update_recipe_place_state("dev", first, None, move |_, state| {
                    state.podman.remove(&place);
                })
                .await
                .unwrap()
                .expect("premise: the recipe exists");
        }
        store
            .register_pending_session_container(
                "farhelm-sess-identity".into(),
                "dev".into(),
                first.id,
                None,
            )
            .await
            .unwrap();
        assert_eq!(
            store
                .claim_podman_place(first, endpoint(1000), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Changed),
        );
        assert_eq!(
            store
                .claim_podman_place(
                    second,
                    endpoint(1001),
                    Some("supervisor-install".into()),
                    None
                )
                .await
                .unwrap(),
            Some(PlaceClaim::Twin {
                owner: first.id,
                name: "place-first.test".into()
            }),
            "even a pending container makes the original place claim in use"
        );
        let dialed = DialedAs::of(first);
        store
            .record_first_contact(first.id, &dialed, "before")
            .await
            .unwrap();
        store
            .adopt_identity(first.id, &dialed, "before", "after")
            .await
            .unwrap();
        assert_eq!(
            store.podman_place_identity(first.id).await.unwrap(),
            Some(endpoint(1001)),
            "adoption must keep the place needed by the pending container",
        );
    }

    /// Destination edits release an unused claim even if the new route never
    /// answers. A late probe cannot restore the old claim.
    #[farhelm_testtrace::test]
    async fn podman_place_claim_rejects_a_probe_from_before_a_retarget() {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let host = store
            .add_ssh_host("place-before.test", None, None)
            .await
            .unwrap();
        let alternate = store
            .add_ssh_host("place-alternate.test", None, None)
            .await
            .unwrap();
        let old = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        let identity = PodmanPlaceIdentity {
            machine_id: "1".repeat(32),
            uid: 1000,
        };
        assert_eq!(
            store
                .claim_podman_place(&old, identity.clone(), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None }),
        );
        store
            .update_ssh_destination(host, "place-after.test")
            .await
            .unwrap();
        let new = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert_eq!(new.destination.as_deref(), Some("place-after.test"));
        assert_eq!(
            store
                .claim_podman_place(&old, identity.clone(), None, None)
                .await
                .unwrap(),
            None
        );
        let alternate = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == alternate)
            .unwrap();
        assert_eq!(
            store
                .claim_podman_place(&alternate, identity, None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None }),
        );
    }

    /// Reclaiming the same endpoint after an SSH-mode change cannot admit an
    /// old probe or let it record new recipe work against the parked route.
    #[farhelm_testtrace::test]
    async fn podman_place_guards_reject_the_previous_ssh_mode() {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let place = store.add_ssh_host("build-box", None, None).await.unwrap();
        crate::environment::recipes::tests_support::create(&store, "dev").await;
        let current = || async {
            store
                .list_hosts()
                .await
                .unwrap()
                .into_iter()
                .find(|row| row.id == place)
                .unwrap()
        };
        let old = current().await;
        let identity = PodmanPlaceIdentity {
            machine_id: "1".repeat(32),
            uid: 1000,
        };
        assert_eq!(
            store
                .claim_podman_place(&old, identity.clone(), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None })
        );
        assert!(store.set_ssh_tailscale(&old, true).await.unwrap());
        let new = current().await;
        assert!(!old.tailscale && new.tailscale);
        assert_eq!(old.destination, new.destination);
        assert_eq!(old.entry_uuid, new.entry_uuid);
        assert_eq!(
            store
                .claim_podman_place(&new, identity.clone(), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None })
        );
        assert!(
            !store
                .owns_podman_place(old.clone(), identity.clone())
                .await
                .unwrap()
        );
        assert!(
            store
                .owns_podman_place(new.clone(), identity.clone())
                .await
                .unwrap()
        );
        for claim in [None, Some(&identity)] {
            let refusal = store
                .update_recipe_place_state("dev", &old, claim, |_, _| ())
                .await
                .unwrap_err();
            assert!(
                refusal.to_string().contains("the container place changed"),
                "{refusal:#}"
            );
        }
        assert_eq!(
            store
                .update_recipe_place_state("dev", &new, Some(&identity), |_, _| ())
                .await
                .unwrap(),
            Some(())
        );
    }

    /// A pending row owns cleanup before a custom image reveals its account.
    /// Neither pending-send nor canonical ID can skip that observation, and
    /// the observed account, place and facts write must reject a changed
    /// binding or a place without the selected machine and account. A claim
    /// that matches only the machine, or only the account, is not enough.
    #[farhelm_testtrace::test]
    async fn pending_login_and_selected_facts_are_admitted_atomically_before_send() {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let place_row = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .next()
            .unwrap();
        let place = place_row.id;
        let host = store
            .register_pending_session_container(
                "farhelm-sess-observed".into(),
                "dev".into(),
                place,
                None,
            )
            .await
            .unwrap();
        let row = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert!(row.podman.as_ref().unwrap().login.is_none());
        assert!(
            !store
                .set_podman_pending_create(host, Some(42))
                .await
                .unwrap()
        );
        assert!(
            !store
                .set_podman_container_id(host, &"a".repeat(64))
                .await
                .unwrap()
        );
        let facts = crate::environment::recipes::PreparedInstallFacts {
            home: "/home/image-user".into(),
            farhelm_path: "/home/image-user/farhelm".into(),
            state_dir: "/home/image-user/state".into(),
            farhelm_version: "fixture-version".into(),
        };
        let login = ContainerUser {
            name: "image-user".into(),
            home: "/home/image-user".into(),
            uid: 1234,
        };
        let guard = PodmanInstallGuard::of(&row).unwrap();
        let identity = PodmanPlaceIdentity::from_parts(&"1".repeat(32), 1000).unwrap();
        assert!(
            !store
                .set_podman_prepared_create(guard.clone(), 41, &facts, &login, Some(&identity))
                .await
                .unwrap(),
            "the first send must be backed by a durable place claim"
        );
        assert_eq!(
            store
                .claim_podman_place(&place_row, identity.clone(), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None })
        );
        for (difference, machine, uid) in [
            ("another account on the claimed machine", "1", 1001),
            ("the same account on another machine", "2", 1000),
        ] {
            let unclaimed = PodmanPlaceIdentity::from_parts(&machine.repeat(32), uid).unwrap();
            assert!(
                !store
                    .set_podman_prepared_create(guard.clone(), 41, &facts, &login, Some(&unclaimed))
                    .await
                    .unwrap(),
                "{difference} is not covered by the claim"
            );
        }
        assert!(
            store
                .set_podman_prepared_create(guard.clone(), 42, &facts, &login, Some(&identity))
                .await
                .unwrap()
        );
        assert!(
            !store
                .set_podman_prepared_create(guard, 43, &facts, &login, Some(&identity))
                .await
                .unwrap(),
            "the old no-login binding cannot overwrite a sent create"
        );
        let current = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        let binding = current.podman.unwrap();
        assert_eq!(binding.login_user().unwrap(), login);
        assert_eq!(binding.pending_create_at, Some(42));
        assert_eq!(binding.place_identity, Some(identity));
        assert_eq!(
            store.podman_prepared_install(host).await.unwrap(),
            Some(facts)
        );
        assert!(
            store
                .set_podman_container_id(host, &"a".repeat(64))
                .await
                .unwrap()
        );
    }

    /// A fixture chooses all creation coordinates before provider work, so
    /// roundtrip assertions can distinguish durable intent from inferred state.
    fn registration(place_host: HostId, suffix: &str) -> NewPodmanHost {
        NewPodmanHost {
            name: format!("farhelm-sess-test-{suffix}"),
            recipe: "dev".into(),
            place_host,
            user: "developer".into(),
            home: "/home/developer".into(),
            uid: 1000,
        }
    }

    /// Pending creation and canonical identity must survive a helm restart.
    /// Ordinary SSH registration must never be able to counterfeit this kind.
    #[farhelm_testtrace::test]
    async fn container_registration_roundtrips_pending_and_canonical_id() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let place = store.list_hosts().await.unwrap()[0].id;
        let host = store
            .register_session_container(registration(place, "roundtrip"))
            .await
            .unwrap();
        let initial = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert_eq!(initial.kind, HostKind::Podman);
        assert!(initial.session_owned && initial.yolo_without_asking);
        assert!(initial.tensorlake.is_none());
        assert_eq!(initial.podman.as_ref().unwrap().container_id, None);
        assert!(
            store
                .add_ssh_host("podman:forged", None, None)
                .await
                .is_err()
        );
        assert!(
            store
                .set_podman_pending_create(host, Some(123))
                .await
                .unwrap()
        );
        drop(store);
        let store = HelmStore::open(&path).await.unwrap();
        let pending = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert_eq!(
            pending.podman.as_ref().unwrap().pending_create_at,
            Some(123)
        );
        assert!(store.set_podman_container_id(host, "short").await.is_err());
        let id = "a".repeat(64);
        assert!(store.set_podman_container_id(host, &id).await.unwrap());
        assert!(
            !store
                .set_podman_container_id(host, &"b".repeat(64))
                .await
                .unwrap()
        );
        let recorded = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        assert_eq!(
            recorded.podman.as_ref().unwrap().container_id.as_deref(),
            Some(id.as_str())
        );
        assert_eq!(recorded.podman.as_ref().unwrap().pending_create_at, None);
        assert!(
            store.remove_ssh_host(host).await.is_err(),
            "forgetting an owned resource needs provider proof"
        );
        assert!(
            store
                .register_session_container(registration(host, "nested"))
                .await
                .is_err()
        );
    }

    /// The removal refusal covers every referring row before a container exists,
    /// and the database foreign key guards writers that bypass the public store
    /// API. The user cleans up by that list, so a name missing from it would
    /// send them back once more for each container.
    #[farhelm_testtrace::test]
    async fn place_removal_names_all_referring_containers() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let place = store
            .add_ssh_host("place.example", None, None)
            .await
            .unwrap();
        store
            .register_session_container(registration(place, "first"))
            .await
            .unwrap();
        store
            .register_session_container(registration(place, "second"))
            .await
            .unwrap();
        assert_eq!(
            store.remove_ssh_host(place).await.unwrap_err().to_string(),
            "This host still has containers to delete first: farhelm-sess-test-first, \
             farhelm-sess-test-second."
        );
        let conn = Connection::open(path).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        assert!(
            conn.execute("DELETE FROM hosts WHERE id = ?1", [place])
                .is_err()
        );
    }

    /// Why this matters: containers live in one account's Podman storage on one
    /// machine. An address that reaches any other would leave them unusable and
    /// impossible to clean up, so while containers refer to a host, only an
    /// address confirmed for its recorded machine and account may be written,
    /// and the write itself has to notice that the record moved meanwhile.
    ///
    /// Specification, for a host that a container refers to: an unconfirmed
    /// address is refused with nothing changed, and re-sending the stored one is
    /// allowed; the check that runs before a save accepts the address and writes
    /// nothing. A confirmed address is refused, with nothing changed, when it was
    /// confirmed for another account or against settings the entry no longer has;
    /// for the recorded one it is written, and the claim and the container's row
    /// stay.
    #[farhelm_testtrace::test]
    async fn a_referenced_place_moves_only_to_an_address_confirmed_for_its_claim() {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let place = store
            .add_ssh_host("place.example", None, None)
            .await
            .unwrap();
        let current = async || {
            store
                .list_hosts()
                .await
                .unwrap()
                .into_iter()
                .find(|row| row.id == place)
                .unwrap()
        };
        let row = current().await;
        let identity = PodmanPlaceIdentity::from_parts(&"a".repeat(32), 1000).unwrap();
        assert_eq!(
            store
                .claim_podman_place(&row, identity.clone(), None, None)
                .await
                .unwrap(),
            Some(PlaceClaim::Owned { displaced: None }),
        );
        let container = store
            .register_session_container(registration(place, "kept"))
            .await
            .unwrap();
        let unchanged = async |attempt: &str| {
            assert_eq!(
                current().await.destination.as_deref(),
                Some("place.example"),
                "{attempt}"
            );
            assert_eq!(
                store.podman_place_identity(place).await.unwrap().as_ref(),
                Some(&identity),
                "{attempt}"
            );
        };

        store
            .check_ssh_destination(place, "new.example")
            .await
            .expect("the check leaves references to the save");
        unchanged("check").await;
        let refusal = store
            .update_ssh_destination(place, "new.example")
            .await
            .unwrap_err()
            .to_string();
        assert!(refusal.contains("confirm the new address"), "{refusal}");
        unchanged("unconfirmed").await;
        store
            .update_ssh_destination(place, "place.example")
            .await
            .expect("the stored address moves nothing");
        unchanged("the stored address").await;

        let other = PodmanPlaceIdentity::from_parts(&"a".repeat(32), 1001).unwrap();
        let mut stale = row.clone();
        stale.destination = Some("earlier.example".into());
        for (attempt, row, identity) in [
            ("another account", &row, &other),
            ("settings the entry no longer has", &stale, &identity),
        ] {
            let refusal = store
                .update_confirmed_ssh_destination(row, "new.example", identity)
                .await
                .unwrap_err()
                .to_string();
            assert!(
                refusal.contains("changed while Farhelm was checking"),
                "{refusal}"
            );
            unchanged(attempt).await;
        }

        store
            .update_confirmed_ssh_destination(&row, "new.example", &identity)
            .await
            .unwrap();
        assert_eq!(current().await.destination.as_deref(), Some("new.example"));
        assert_eq!(
            store.podman_place_identity(place).await.unwrap(),
            Some(identity),
            "the claim names the machine, which has not changed"
        );
        assert!(
            store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .any(|row| row.id == container)
        );
    }

    /// The provider column is part of every kind decode, including scalar
    /// appearance and alias readers that could otherwise misclassify corruption.
    #[farhelm_testtrace::test]
    async fn unknown_environment_provider_refuses_registry_reads_and_writes() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let place = store.list_hosts().await.unwrap()[0].id;
        let host = store
            .register_session_container(registration(place, "unknown"))
            .await
            .unwrap();
        let conn = Connection::open(path).unwrap();
        conn.execute(
            "UPDATE hosts SET environment_provider = 'future' WHERE id = ?1",
            [host],
        )
        .unwrap();
        assert!(store.list_hosts().await.is_err());
        assert!(store.update_alias(host, Some("new alias")).await.is_err());
        assert!(store.remove_ssh_host(host).await.is_err());
    }

    /// A probe cannot refresh a row whose provider changed to an unknown
    /// discriminator. Decode inside the write transaction so earlier reads
    /// cannot authorize convergence after the row changes.
    #[farhelm_testtrace::test]
    async fn unknown_provider_refuses_discovered_ssh_convergence_without_mutation() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let destination = "kept@unknown.example";
        let host = store
            .add_ssh_host(destination, Some("/old/farhelm"), Some("/old/state"))
            .await
            .unwrap();
        let conn = Connection::open(path).unwrap();
        conn.execute(
            "UPDATE hosts SET tensorlake_sandbox = 'kept', environment_provider = 'future' WHERE id = ?1",
            [host],
        ).unwrap();
        let coordinates = || {
            conn.query_row(
                "SELECT remote_farhelm, remote_state_dir, host_identity FROM hosts WHERE id = ?1",
                [host],
                |row| {
                    Ok((
                        row.get::<_, Option<String>>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, Option<String>>(2)?,
                    ))
                },
            )
            .unwrap()
        };
        let before = coordinates();
        assert_eq!(
            before,
            (Some("/old/farhelm".into()), Some("/old/state".into()), None)
        );

        assert!(
            store
                .register_probed_ssh_host(
                    destination,
                    Some("/new/farhelm"),
                    Some("/new/state"),
                    Some("new-identity"),
                    None,
                )
                .await
                .is_err()
        );

        assert_eq!(coordinates(), before);
    }

    /// A schema upgrade must preserve the table itself and every existing
    /// host binding. Rebuilding hosts would cascade unrelated dependent state.
    #[farhelm_testtrace::test]
    async fn schema_83_appends_columns_without_rebuilding_hosts() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("helm.db");
        let store = HelmStore::open(&path).await.unwrap();
        let ssh = store
            .add_ssh_host("existing.example", None, None)
            .await
            .unwrap();
        store
            .register_tensorlake_host(NewTensorlakeHost {
                destination: "old@old.sandbox.tensorlake.ai".into(),
                entry: NewHostEntry::new(Some("old sandbox")).unwrap(),
                sandbox: "old".into(),
                recipe: "dev".into(),
                resources: farhelm_proto::tensorlake::recipes::RecipeSize {
                    cpus: 2,
                    memory_gb: 4,
                    disk_gb: 10,
                },
            })
            .await
            .unwrap();
        let before = store.list_hosts().await.unwrap();
        drop(store);
        let rootpage;
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE migration_sentinel (host_id INTEGER REFERENCES hosts(id) ON DELETE CASCADE, payload TEXT);
                 ALTER TABLE hosts DROP COLUMN provisioning_warning_json;
                 ALTER TABLE hosts DROP COLUMN tensorlake_key_fingerprint;
                 ALTER TABLE hosts DROP COLUMN managed_by;
                 ALTER TABLE hosts DROP COLUMN environment_suspend_cause;
                 -- Both CHECKs name environment_provider.
                 ALTER TABLE hosts DROP COLUMN tunnels_json;
                 ALTER TABLE hosts DROP COLUMN credentials_json;
                 DROP INDEX hosts_place_host;
                 ALTER TABLE hosts DROP COLUMN environment_provider;
                 ALTER TABLE hosts DROP COLUMN place_host;
                 ALTER TABLE hosts DROP COLUMN podman_container_id;
                 ALTER TABLE hosts DROP COLUMN podman_user;
                 ALTER TABLE hosts DROP COLUMN podman_home;
                 ALTER TABLE hosts DROP COLUMN podman_uid;
                 ALTER TABLE hosts DROP COLUMN podman_pending_create_at;
                 PRAGMA user_version = 82;"
            ).unwrap();
            conn.execute(
                "INSERT INTO migration_sentinel VALUES (?1, 'retained')",
                [ssh],
            )
            .unwrap();
            rootpage = conn
                .query_row(
                    "SELECT rootpage FROM sqlite_master WHERE name = 'hosts'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap();
        }
        let store = HelmStore::open(&path).await.unwrap();
        assert_eq!(store.list_hosts().await.unwrap(), before);
        let conn = Connection::open(path).unwrap();
        assert_eq!(
            conn.query_row(
                "SELECT rootpage FROM sqlite_master WHERE name = 'hosts'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            rootpage
        );
        assert_eq!(
            conn.query_row("SELECT payload FROM migration_sentinel", [], |row| row
                .get::<_, String>(
                0
            ))
            .unwrap(),
            "retained"
        );
    }

    /// The container half of the store's
    /// `a_sandboxs_new_install_paths_clear_who_manages_it`, for the same reason: this write is
    /// separate SQL. Specified: setup finding the stored install paths keeps the record of who
    /// manages the container, and other paths clear it (R-F3K7T).
    #[farhelm_testtrace::test]
    async fn a_containers_new_install_paths_clear_who_manages_it() {
        async fn row(store: &HelmStore, host: HostId) -> HostRow {
            let rows = store.list_hosts().await.unwrap();
            rows.into_iter().find(|row| row.id == host).unwrap()
        }
        /// Admit an install at `farhelm`, inspected against the row as it is now.
        async fn admit(store: &HelmStore, host: HostId, farhelm: &str) {
            let guard = PodmanInstallGuard::of(&row(store, host).await).unwrap();
            assert!(
                store
                    .admit_podman_install(guard, farhelm, "/home/developer/state")
                    .await
                    .unwrap()
            );
        }
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let place = store.list_hosts().await.unwrap()[0].id;
        let host = store
            .register_session_container(registration(place, "reinstalled"))
            .await
            .unwrap();
        store
            .set_podman_container_id(host, &"a".repeat(64))
            .await
            .unwrap();
        admit(&store, host, "/one/farhelm").await;
        let dialed = DialedAs::of(&row(&store, host).await);
        assert!(
            store
                .record_host_manager(host, &dialed, KnownManager::ThisFarhelm)
                .await
                .unwrap()
        );
        admit(&store, host, "/one/farhelm").await;
        assert_eq!(
            row(&store, host).await.known_manager,
            Some(KnownManager::ThisFarhelm)
        );
        admit(&store, host, "/two/farhelm").await;
        assert_eq!(row(&store, host).await.known_manager, None);
    }

    /// A delayed provisioning completion cannot overwrite coordinates admitted
    /// by another attempt. Cosmetic changes remain outside this guard.
    #[farhelm_testtrace::test]
    async fn container_install_admission_is_bound_to_the_inspected_coordinates() {
        let directory = tempfile::tempdir().unwrap();
        let store = HelmStore::open(&directory.path().join("helm.db"))
            .await
            .unwrap();
        let place = store.list_hosts().await.unwrap()[0].id;
        let host = store
            .register_session_container(registration(place, "admission"))
            .await
            .unwrap();
        store
            .set_podman_container_id(host, &"a".repeat(64))
            .await
            .unwrap();
        let row = store
            .list_hosts()
            .await
            .unwrap()
            .into_iter()
            .find(|row| row.id == host)
            .unwrap();
        let guard = PodmanInstallGuard::of(&row).unwrap();
        assert!(
            store
                .admit_podman_install(guard.clone(), "/bin/farhelm", "/home/developer/state")
                .await
                .unwrap()
        );
        assert!(
            !store
                .admit_podman_install(guard, "/other/farhelm", "/other/state")
                .await
                .unwrap()
        );
    }
}
