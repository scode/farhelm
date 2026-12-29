//! One catalog and one set of routes serve every environment provider.
//! The historical table and URL prefix retain their Tensorlake names.
//! Only the explicit snapshot build route belongs to the Tensorlake adapter.
//!
//! Names are immutable because hosts refer to their recipe by name. Create
//! refuses duplicates and update refuses a missing row. Both write only
//! `spec_json`, which holds choices and credential names. Build engines
//! write `state_json` independently, so a concurrent save cannot discard
//! ownership records. Delete keeps the row until every provider has cleaned up.

use super::build::{
    DeleteAdmissionRefusal, SnapshotClaim, SnapshotDeletionClaims, SnapshotProtection,
};
use anyhow::Context as _;
use axum::{
    Json,
    extract::{Path, Query, State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use farhelm_proto::recipes::{
    CreateRecipe, EndpointSave, EndpointView, RecipeBase, RecipeHost, RecipeInUse, RecipeSave,
    RecipeSize, RecipeView, RecipesView, Tunnel, check_recipe, check_recipe_name, recipe_label,
};
use farhelm_proto::tensorlake::{ForgetEntries, RecordedEntry};
use rusqlite::{Connection, OptionalExtension as _};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::{
    AppState,
    store::{HelmStore, HostId, HostKind, HostRow},
    tensorlake::{
        build::{BuiltSnapshot, FailureRecord, PrepareFailureRecord},
        prepared::PreparedSnapshot,
        reach::KeyFingerprint,
        records::SetAside,
    },
};

/// Coordinates from the actual install plan, retained for clone admission.
/// They carry no supervisor identity. Each environment learns it at hello.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct PreparedInstallFacts {
    pub(crate) home: std::path::PathBuf,
    pub(crate) farhelm_path: std::path::PathBuf,
    pub(crate) state_dir: std::path::PathBuf,
    pub(crate) farhelm_version: String,
}

/// An image provider needs explicit consent to forget an unanswered capture
/// after observing an absent tag. The observation does not settle ownership.
#[derive(Debug, thiserror::Error)]
#[error("couldn't confirm whether a container image finished saving, so Farhelm kept its record")]
pub(crate) struct UnconfirmedImageCapture;

/// Only entries no saved key can confirm go in this question. Reachable
/// current snapshots wait for the answer. An ordinary failure takes
/// precedence over either this question or [`UnconfirmedImageCapture`].
#[derive(Debug, thiserror::Error)]
#[error(
    "{reason}{}Farhelm couldn't confirm that all of this recipe's Tensorlake sandboxes and snapshots were deleted",
    farhelm_proto::text::sentence_gap(.reason)
)]
pub(crate) struct RecipeCleanupUnconfirmed {
    /// A sentence. It ends with a period only if Tensorlake's own words do.
    pub(crate) reason: String,
    pub(crate) entries: Vec<RecordedEntry>,
}

/// One place host's owned Podman artifacts, stored in the recipe's state_json.
/// Empty state loads from older records. Resource IDs remain recorded through
/// failed cleanup, independently of saves to the recipe definition. The provider
/// must recheck image existence on the place host before reusing either image,
/// because a host reinstall can preserve its registry ID while losing storage.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub(crate) struct PodmanRecipeState {
    /// Bounded failure context is presentation only, never cache freshness or
    /// ownership. A later successful attempt clears it.
    pub(crate) last_failure: Option<String>,
    /// A failed replacement can leave a fresh pair available for new launches.
    /// Cleanup warnings and preparation failures do not have that meaning.
    pub(crate) last_failure_from_rebuild: bool,
    pub(crate) image: Option<BuiltImage>,
    pub(crate) prepared: Option<PreparedImage>,
    /// Each field first records its fresh reserved name before run, then the
    /// observed canonical ID. A name authorizes only ownership-checked lookup;
    /// it never permits deleting a collision or forgetting an unanswered send.
    pub(crate) builder_container_id: Option<String>,
    pub(crate) preparer_container_id: Option<String>,
    /// As with Tensorlake's starts, a durable start without a live task is an
    /// interrupted attempt. The next explicit build or lazy preparation owns
    /// its cleanup, with no work scheduled merely by loading the catalog.
    pub(crate) build_started_at: Option<i64>,
    pub(crate) prepare_started_at: Option<i64>,
    /// Replacements are recorded before their predecessors are retired. Only
    /// Farhelm-owned images belong here, never a user-supplied base reference.
    /// A fresh commit tag precedes its send and becomes a canonical image ID
    /// after observation. An unresolved absent tag retains ambiguous ownership.
    pub(crate) retired_images: Vec<String>,
    /// The tag last observed absent. This lets Delete ask for consent on
    /// retry even if that observation took longer than the HTTP reply bound.
    /// The confirmed request checks the host again before forgetting it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) absent_capture: Option<String>,
}

impl PodmanRecipeState {
    /// A recipe cannot be forgotten while a place still records resources or
    /// interrupted work. The provider clears ownership after confirmed cleanup.
    pub(crate) fn needs_cleanup(&self) -> bool {
        self.image.is_some()
            || self.prepared.is_some()
            || self.builder_container_id.is_some()
            || self.preparer_container_id.is_some()
            || self.build_started_at.is_some()
            || self.prepare_started_at.is_some()
            || !self.retired_images.is_empty()
    }
}

/// The software image actually built at one place, with its frozen inputs.
/// Tensorlake's disk floor belongs to its snapshot record alone. Podman applies
/// no resource limits and records no recipe size in its image provenance.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct BuiltImage {
    pub(crate) id: String,
    pub(crate) built_at: i64,
    pub(crate) base: RecipeBase,
    pub(crate) packages: Vec<String>,
    pub(crate) claude_version: Option<String>,
    pub(crate) codex_version: Option<String>,
}

impl BuiltImage {
    /// Whether `recipe` now asks for other software than this image was built
    /// with. Saving a recipe never rebuilds its images, so the two drift apart
    /// until an explicit rebuild.
    ///
    /// Only what goes into the image counts. Credentials and tunnels reach a
    /// container without a rebuild, Podman ignores the size (R-BDE4P), and a
    /// label is only shown. The order of the packages does not count either, as
    /// in the app's own comparison for a snapshot.
    pub(crate) fn differs_from(&self, recipe: &Recipe) -> bool {
        let sorted = |packages: &[String]| {
            let mut packages = packages.to_vec();
            packages.sort();
            packages
        };
        self.base != recipe.base || sorted(&self.packages) != sorted(&recipe.packages)
    }
}

/// A Podman installation checkpoint and the software image it was prepared from.
/// Freshness uses the same three facts as Tensorlake preparation, age, Farhelm
/// version and built-source identity. Credentials remain per-environment work.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct PreparedImage {
    pub(crate) id: String,
    pub(crate) prepared_at: i64,
    pub(crate) farhelm_version: String,
    pub(crate) source_image: String,
    pub(crate) facts: PreparedInstallFacts,
    pub(crate) login: crate::access::ContainerUser,
}

/// An endpoint's persisted selection; the value belongs to the credential table.
#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct StoredEndpoint {
    pub(crate) base_url: String,
    pub(crate) token_credential: Option<String>,
}

/// Secret-bearing input to the pure settings merges, never persisted as a recipe
/// or returned by a route. Only delivery resolves a named value into this shape.
pub(crate) struct ResolvedEndpoint {
    pub(crate) base_url: String,
    pub(crate) token: Option<String>,
    /// Bound to the token by the same catalog read; never inferred from time.
    pub(crate) revision: Option<u64>,
    /// A deleted catalog name may be reused at revision1. Delivery compares
    /// this hidden identity too, so the new value cannot match an old stamp.
    pub(crate) incarnation: Option<String>,
}

/// A recipe's `spec_json`: user choices and credential names, without values.
///
/// Never crosses the HTTP boundary; [`Self::view`] is the only way out.
/// Rows are written only through [`Self::saved`], so a stored recipe has
/// passed `check_recipe` with this build's or an older build's rules.
/// Reads recheck size against the current bounds. Tightening them would
/// require migrating existing rows to keep the catalog readable. Older
/// rows could also carry `claude_login_credential` / `codex_login_credential`;
/// schema 107 strips both, and decoding ignores unknown fields regardless.
#[derive(Clone, Deserialize, Serialize)]
pub(crate) struct Recipe {
    /// Display text beside the name, normalized by [`recipe_label`]. Rows
    /// written before labels existed have none. Nothing but the catalog's
    /// readers may look at it: builds, hosts and credentials go by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) label: Option<String>,
    /// Only a container-only base may omit size. A Podman build ignores
    /// any saved choice, which survives a later switch back to Tensorlake.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) size: Option<RecipeSize>,
    pub(crate) base: RecipeBase,
    pub(crate) packages: Vec<String>,
    pub(crate) claude: Option<StoredEndpoint>,
    pub(crate) codex: Option<StoredEndpoint>,
    pub(crate) github_token_credential: Option<String>,
    pub(crate) tunnels: Vec<Tunnel>,
}

impl Recipe {
    /// Builders and host plans need concrete resources. Base compatibility
    /// is checked separately because recovery can still use a recorded host's
    /// allocation after its recipe switches to a container image.
    pub(crate) fn sandbox_size(&self) -> anyhow::Result<RecipeSize> {
        let size = self
            .size
            .ok_or_else(|| anyhow::anyhow!("the recipe has no sandbox size"))?;
        farhelm_proto::recipes::check_size(size).map_err(anyhow::Error::msg)?;
        Ok(size)
    }

    /// Validate and normalize choices without resolving secret values. The caller
    /// checks credential references inside its write transaction. Packages keep
    /// their given order with exact duplicates removed.
    pub(crate) fn saved(mut save: RecipeSave) -> Result<Self, String> {
        check_recipe(&save)?;
        let mut seen = std::collections::HashSet::new();
        save.packages.retain(|package| seen.insert(package.clone()));
        let claude =
            resolve_endpoint(save.claude).map_err(|reason| format!("Claude Code: {reason}"))?;
        let codex = resolve_endpoint(save.codex).map_err(|reason| format!("Codex: {reason}"))?;
        Ok(Self {
            label: save.label.as_deref().and_then(recipe_label),
            size: save.size,
            base: save.base,
            packages: save.packages,
            claude,
            codex,
            github_token_credential: save.github_token_credential,
            tunnels: save.tunnels,
        })
    }

    /// Only credential names travel with the recipe. The catalog retains its
    /// original flat fields for the account's snapshot jobs.
    pub(crate) fn view(
        &self,
        name: &str,
        account: farhelm_proto::TensorlakeRecipeDetails,
        cleanup_pending: bool,
    ) -> RecipeView {
        let endpoint = |endpoint: &Option<StoredEndpoint>| {
            endpoint.as_ref().map(|endpoint| EndpointView {
                base_url: endpoint.base_url.clone(),
                token_credential: endpoint.token_credential.clone(),
            })
        };
        RecipeView {
            name: name.to_string(),
            label: self.label.clone(),
            size: self.size,
            base: self.base.clone(),
            packages: self.packages.clone(),
            claude: endpoint(&self.claude),
            codex: endpoint(&self.codex),
            github_token_credential: self.github_token_credential.clone(),
            tunnels: self.tunnels.clone(),
            snapshot: account.snapshot,
            build: account.build,
            prepared: account.prepared,
            preparation: account.preparation,
            cleanup_pending,
        }
    }
}

/// Parse the URL with the server's full parser after the shared structural
/// check. The selected credential name survives a URL change deliberately:
/// the editor selects an identity, not an unseen token-preservation action.
///
/// Shared by recipe saves and ordinary SSH host credential saves
/// (`crate::credentials::StoredHostCredentials::saved`), so both store an
/// endpoint only after the same parse.
pub(crate) fn resolve_endpoint(
    save: Option<EndpointSave>,
) -> Result<Option<StoredEndpoint>, &'static str> {
    let Some(save) = save else {
        return Ok(None);
    };
    reqwest::Url::parse(&save.base_url)
        .map_err(|_| "use an http or https base URL without credentials, query or fragment")?;
    Ok(Some(StoredEndpoint {
        base_url: save.base_url,
        token_credential: save.token_credential,
    }))
}

/// A recipe's state_json owns artifacts independently at every place.
/// Tensorlake's historical fields retain their flat stored shape, while
/// Podman records are keyed by place host. Saves never retire artifacts.
/// A successful replacement build records the replacement first. `{}` decodes to the
/// default; unknown fields are ignored so an older helm can read a newer
/// state.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub(crate) struct RecipeState {
    /// Podman storage is scoped to a place host's Unix account. Tensorlake's
    /// existing fields stay flat and unchanged so every stored snapshot and
    /// pending-create marker retains its historical meaning. Empty maps are
    /// omitted, preserving Tensorlake-only writes byte-for-field.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) podman: BTreeMap<HostId, PodmanRecipeState>,
    /// The built software layer from which preparation starts.
    pub(crate) snapshot: Option<BuiltSnapshot>,
    /// Current installation checkpoint; failures preserve its provenance even
    /// when age, Farhelm version or a newer built source makes it unusable.
    pub(crate) prepared: Option<PreparedSnapshot>,
    /// Preparation owns a distinct sandbox and pending request, so a rebuild
    /// cannot mistake installation work for its own interrupted builder.
    pub(crate) preparer_sandbox_id: Option<String>,
    pub(crate) prepare_pending_create_at: Option<i64>,
    /// The key that sent that create, as for [`Self::pending_create_key`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) prepare_pending_create_key: Option<KeyFingerprint>,
    pub(crate) prepare_started_at: Option<i64>,
    pub(crate) last_prepare_failure: Option<PrepareFailureRecord>,
    /// The builder sandbox, from right after create (or from when one is
    /// found by its name) until it is terminated and its snapshots are
    /// deleted.
    pub(crate) builder_sandbox_id: Option<String>,
    /// When a builder create was sent whose outcome Farhelm does not know
    /// yet: written before the request goes out, cleared when the builder's
    /// ID is recorded, when Tensorlake refused the create outright, or when
    /// a lookup of the builder's name under the key that sent the create finds
    /// nothing at least [`crate::environment::build::CREATE_SETTLE_SECS`]
    /// later (R-YY269, R-689P5). While set, the next build and the recipe's
    /// deletion must look the name up.
    pub(crate) pending_create_at: Option<i64>,
    /// The key that sent that create. `None` when unknown, for a create sent
    /// before Farhelm recorded keys, which no lookup then settles as absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) pending_create_key: Option<KeyFingerprint>,
    /// Set when a build starts and cleared when it ends either way; set with
    /// no live build means the helm stopped mid-build.
    pub(crate) build_started_at: Option<i64>,
    pub(crate) last_failure: Option<FailureRecord>,
    /// Snapshots this recipe no longer uses whose deletion has not succeeded
    /// yet: superseded by a rebuild, or retained from an older helm's
    /// save-time retirement rule.
    pub(crate) retired_snapshots: Vec<String>,
    /// For each sandbox and snapshot ID recorded here, a key known to reach
    /// it. An ID without one has an unknown key, and then "not found" does not
    /// end its record ([`crate::tensorlake::reach`]). Written through the
    /// methods in [`crate::tensorlake::records`], and pruned on every write.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) tensorlake_keys: BTreeMap<String, KeyFingerprint>,
    /// Machines and creates that a key could not confirm, moved out of their
    /// place so that the recipe can go on building.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) set_aside: Vec<SetAside>,
}

impl RecipeState {
    /// A Delete can ask again from local state once a provider observed
    /// absence. An observation is usable only while its tag is still recorded.
    pub(crate) fn needs_capture_consent(&self) -> bool {
        self.podman.values().any(|state| {
            state
                .absent_capture
                .as_ref()
                .is_some_and(|tag| state.retired_images.contains(tag))
        })
    }

    /// Shrinking a recipe leaves its built snapshot intact. Compare the
    /// recorded disk with the proposed allocation even if preparation looks
    /// fresh. This local read cannot pin the source for later use (R-623VR).
    /// When a build is required but outside the offer, use the caller's
    /// short status label or full refusal with the remedy.
    pub(super) fn source_refusal(
        &self,
        scope: &farhelm_proto::environment::CreationScope,
        missing: &str,
    ) -> Option<String> {
        match scope.place {
            farhelm_proto::Place::TensorlakeAccount => {
                let Some(snapshot) = &self.snapshot else {
                    return (!scope.allow_build).then(|| missing.to_owned());
                };
                let disk = snapshot.disk_gb;
                (disk > scope.size?.disk_gb).then(|| {
                    format!(
                        "This recipe's snapshot needs at least {disk} GB of disk. Increase the recipe's disk size or rebuild the snapshot."
                    )
                })
            }
            farhelm_proto::Place::PodmanHost(_) => None,
        }
    }

    /// Agent preflight and session admission both check their own local
    /// read. A missing snapshot requires a separate build, while a container
    /// image can be built lazily on its host.
    pub(crate) fn require_launch_source(
        &self,
        scope: &farhelm_proto::environment::CreationScope,
    ) -> Result<(), String> {
        if let Some(reason) = self.source_refusal(
            scope,
            "This recipe has no built snapshot. Build it in Settings → Recipes first.",
        ) {
            return Err(reason);
        }
        Ok(())
    }

    /// Tensorlake cleanup must not demand an account key for Podman-only
    /// ownership. The store's final guard still aggregates every provider.
    pub(crate) fn tensorlake_needs_cleanup(&self) -> bool {
        self.snapshot.is_some()
            || self.prepared.is_some()
            || self.preparer_sandbox_id.is_some()
            || self.prepare_pending_create_at.is_some()
            || self.prepare_started_at.is_some()
            || self.builder_sandbox_id.is_some()
            || self.pending_create_at.is_some()
            || self.build_started_at.is_some()
            || !self.retired_snapshots.is_empty()
            || !self.set_aside.is_empty()
    }

    /// Recorded places remain available to cleanup even when a probe is
    /// unusable. This shared layout is an exhaustive provider decision home.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) fn recorded_places(&self) -> Vec<farhelm_proto::Place> {
        self.state_places()
            .filter(|place| self.has_resources(*place))
            .collect()
    }

    /// The flat account fields and each host entry may carry recipe state.
    fn state_places(&self) -> impl Iterator<Item = farhelm_proto::Place> + '_ {
        std::iter::once(farhelm_proto::Place::TensorlakeAccount).chain(
            self.podman
                .keys()
                .copied()
                .map(farhelm_proto::Place::PodmanHost),
        )
    }

    /// A listed place can show a failed attempt even if it owns no resources.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) fn has_visible_state(&self, place: farhelm_proto::Place) -> bool {
        self.has_resources(place)
            || match place {
                farhelm_proto::Place::TensorlakeAccount => {
                    self.last_failure.is_some() || self.last_prepare_failure.is_some()
                }
                farhelm_proto::Place::PodmanHost(host) => self
                    .podman
                    .get(&host)
                    .is_some_and(|state| state.last_failure.is_some()),
            }
    }

    /// The shared state layout is exhaustive: a new place must decide how
    /// its recorded resources participate in catalog cleanup and projection.
    #[warn(clippy::wildcard_enum_match_arm)]
    pub(crate) fn has_resources(&self, place: farhelm_proto::Place) -> bool {
        match place {
            farhelm_proto::Place::TensorlakeAccount => self.tensorlake_needs_cleanup(),
            farhelm_proto::Place::PodmanHost(host) => self
                .podman
                .get(&host)
                .is_some_and(PodmanRecipeState::needs_cleanup),
        }
    }
    /// An import must respect the same ownership as Delete's final check
    /// in [`Self::recorded_places`]. A build start keeps deletion on the
    /// cleanup path, but does not authorize adopting a sandbox by name.
    /// That needs the pending-create marker written before the request.
    pub(crate) fn needs_cleanup(&self) -> bool {
        self.state_places().any(|place| self.has_resources(place))
    }
}

/// One provider's share of the recipe places collection for a recipe with
/// nothing built, as [`example_place`] describes it.
pub(crate) struct ExamplePlace {
    /// A place of this provider whose identity takes the most space.
    pub(crate) place: farhelm_proto::Place,
    /// What the place's entry says about the provider's own build state.
    pub(crate) details: farhelm_proto::RecipePlaceDetails,
    /// How many places of this provider the machine has.
    pub(crate) count: u64,
}

/// What `provider` adds to the recipe places the app is sent, for sizing them
/// before a configuration is exported or imported
/// ([`crate::store::config_bundle`]).
///
/// Entries for two hosts differ only in the host ID, so one example with the
/// longest ID, counted `container_hosts` times, is an upper bound for all of a
/// host-backed provider's places. The match is exhaustive so that a new
/// provider has to say what its places cost instead of counting as nothing.
#[warn(clippy::wildcard_enum_match_arm)]
pub(crate) fn example_place(
    provider: farhelm_proto::ProviderKind,
    container_hosts: u64,
) -> ExamplePlace {
    use farhelm_proto::{Place, ProviderKind, RecipePlaceDetails};
    match provider {
        ProviderKind::Tensorlake => ExamplePlace {
            place: Place::TensorlakeAccount,
            details: RecipePlaceDetails::Tensorlake(Box::new(unbuilt_tensorlake_details())),
            count: 1,
        },
        ProviderKind::Podman => ExamplePlace {
            place: Place::PodmanHost(HostId::MAX),
            details: RecipePlaceDetails::Podman {
                changed_since_built: false,
                claude_version: None,
                codex_version: None,
            },
            count: container_hosts,
        },
    }
}

/// A recipe with nothing built, as every imported recipe is: a bundle carries
/// no artifacts.
pub(crate) fn unbuilt_tensorlake_details() -> farhelm_proto::TensorlakeRecipeDetails {
    farhelm_proto::TensorlakeRecipeDetails {
        snapshot: None,
        build: farhelm_proto::recipes::BuildView::Idle,
        prepared: None,
        preparation: farhelm_proto::recipes::PrepareView::Idle,
    }
}

/// Shared freshness has exactly three inputs. Version wins display precedence,
/// then source, then strictly-more-than24hours; clock rollback adds no rule.
pub(crate) fn prepared_stale_reason(
    prepared_at: i64,
    prepared_version: &str,
    prepared_source: &str,
    now: i64,
    version: &str,
    source: Option<&str>,
) -> Option<farhelm_proto::recipes::PreparedStaleReason> {
    use farhelm_proto::recipes::PreparedStaleReason;
    if prepared_version != version {
        Some(PreparedStaleReason::FarhelmUpdated)
    } else if source != Some(prepared_source) {
        Some(PreparedStaleReason::SnapshotRebuilt)
    } else if now.saturating_sub(prepared_at) > 86_400 {
        Some(PreparedStaleReason::Expired)
    } else {
        None
    }
}

/// The request body cap for recipe writes. 500 typical package names, a few
/// tunnels and two endpoints fit with room to spare. This also bounds literal
/// container image references and login users, whose syntax belongs to Podman
/// and image inspection. Other field caps are checked in `check_recipe`.
pub(crate) const BODY_LIMIT: usize = 64 * 1024;

// Catalog storage. Only the build engines write state_json.

/// Decode a stored state. A state that does not decode is an error rather
/// than the default: the default would forget recorded IDs of billed
/// resources.
fn decode_state(name: &str, json: &str) -> anyhow::Result<RecipeState> {
    serde_json::from_str(json).map_err(|diagnostic| {
        UnreadableRecipe {
            name: name.into(),
            part: "build state",
            diagnostic,
        }
        .into()
    })
}

/// Registration and deletion both check for a row by name. Neither needs
/// to interpret what the recipe would build or what it already owns.
fn recipe_exists(conn: &Connection, name: &str) -> anyhow::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM tensorlake_recipes WHERE name = ?1)",
        [name],
        |row| row.get(0),
    )
    .context("checking for a Tensorlake recipe")
}

impl HelmStore {
    /// Template placement can refer to a recipe that a later template
    /// overrides. Only the names need to be readable to resolve that stack.
    pub(crate) async fn tensorlake_recipe_names(&self) -> anyhow::Result<Vec<String>> {
        self.conn()
            .call("Tensorlake recipe name read task panicked", |conn| {
                let mut stmt = conn
                    .prepare("SELECT name FROM tensorlake_recipes ORDER BY name")
                    .context("preparing the Tensorlake recipe name read")?;
                stmt.query_map([], |row| row.get(0))
                    .context("reading Tensorlake recipe names")?
                    .collect::<Result<_, _>>()
                    .context("reading Tensorlake recipe names")
            })
            .await
    }

    /// Recheck that the recipe still exists after locking its source or
    /// registering a host. Neither check needs to validate the definition.
    pub(crate) async fn tensorlake_recipe_exists(&self, name: &str) -> anyhow::Result<bool> {
        let name = name.to_owned();
        self.conn()
            .call("Tensorlake recipe lookup task panicked", move |conn| {
                recipe_exists(conn, &name)
            })
            .await
    }

    /// Settings such as tunnels apply independently of past build results.
    /// Only a missing row gives `None`. Unreadable settings are an error.
    pub(crate) async fn tensorlake_recipe_spec(
        &self,
        name: &str,
    ) -> anyhow::Result<Option<Recipe>> {
        let name = name.to_owned();
        self.conn()
            .call("Tensorlake recipe read task panicked", move |conn| {
                let spec: Option<String> = conn
                    .query_row(
                        "SELECT spec_json FROM tensorlake_recipes WHERE name = ?1",
                        [&name],
                        |row| row.get(0),
                    )
                    .optional()
                    .context("reading a Tensorlake recipe")?;
                spec.map(|json| decode_spec(&name, &json)).transpose()
            })
            .await
    }

    /// Ownership checks need every build record, even when a definition
    /// can't be read. Never return a partial inventory on a decode error.
    pub(crate) async fn tensorlake_recipe_states(
        &self,
    ) -> anyhow::Result<Vec<(String, RecipeState)>> {
        self.conn()
            .call("Tensorlake recipe state read task panicked", |conn| {
                let mut stmt = conn
                    .prepare("SELECT name, state_json FROM tensorlake_recipes ORDER BY name")
                    .context("preparing the Tensorlake build state read")?;
                let mut rows = stmt.query([]).context("reading Tensorlake build state")?;
                let mut states = Vec::new();
                while let Some(row) = rows.next().context("reading Tensorlake build state")? {
                    let name: String = row.get(0)?;
                    let state = decode_state(&name, &row.get::<_, String>(1)?)?;
                    states.push((name, state));
                }
                Ok(states)
            })
            .await
    }

    /// Read the recorded resources and progress without consulting the
    /// current definition. A later build-state write still checks both.
    pub(crate) async fn tensorlake_recipe_state(
        &self,
        name: &str,
    ) -> anyhow::Result<Option<RecipeState>> {
        let name = name.to_owned();
        self.conn()
            .call("Tensorlake recipe state read task panicked", move |conn| {
                let state: Option<String> = conn
                    .query_row(
                        "SELECT state_json FROM tensorlake_recipes WHERE name = ?1",
                        [&name],
                        |row| row.get(0),
                    )
                    .optional()
                    .context("reading Tensorlake build state")?;
                state.map(|json| decode_state(&name, &json)).transpose()
            })
            .await
    }

    /// Every recipe with its build state, ordered by name.
    pub(crate) async fn tensorlake_recipe_rows(
        &self,
    ) -> anyhow::Result<Vec<(String, Recipe, RecipeState)>> {
        self.conn()
            .call("Tensorlake recipe state read task panicked", |conn| {
                let mut stmt = conn
                    .prepare(
                        "SELECT name, spec_json, state_json FROM tensorlake_recipes ORDER BY name",
                    )
                    .context("preparing the Tensorlake recipe read")?;
                let rows = stmt
                    .query_map([], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, String>(2)?,
                        ))
                    })
                    .context("reading Tensorlake recipes")?
                    .collect::<Result<Vec<_>, _>>()
                    .context("reading Tensorlake recipes")?;
                rows.into_iter()
                    .map(|(name, spec, state)| {
                        let spec = decode_spec(&name, &spec)?;
                        let state = decode_state(&name, &state)?;
                        Ok((name, spec, state))
                    })
                    .collect()
            })
            .await
    }

    /// One recipe with its build state, `None` when no recipe has the name.
    pub(crate) async fn tensorlake_recipe_row(
        &self,
        name: &str,
    ) -> anyhow::Result<Option<(Recipe, RecipeState)>> {
        let name = name.to_string();
        self.conn()
            .call("Tensorlake recipe state read task panicked", move |conn| {
                let row: Option<(String, String)> = conn
                    .query_row(
                        "SELECT spec_json, state_json FROM tensorlake_recipes WHERE name = ?1",
                        [&name],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()
                    .context("reading a Tensorlake recipe")?;
                row.map(|(spec, state)| {
                    Ok((decode_spec(&name, &spec)?, decode_state(&name, &state)?))
                })
                .transpose()
            })
            .await
    }

    /// Read-modify-write one recipe's `state_json` in an immediate
    /// transaction, with its current spec for decisions that depend on it.
    /// `None` when no recipe has the name. Never writes `spec_json`.
    pub(crate) async fn update_tensorlake_recipe_state<T: Send + 'static>(
        &self,
        name: &str,
        change: impl FnOnce(&Recipe, &mut RecipeState) -> T + Send + 'static,
    ) -> anyhow::Result<Option<T>> {
        self.write_recipe_state(name, None, change).await
    }

    /// A place-backed engine records helper intent before run. Validate its
    /// current place in that same write transaction, so place removal cannot
    /// leave newly recorded ownership at an already forgotten endpoint. Entry
    /// UUID, kind, destination and SSH mode bind the row paired with its
    /// probe and commands. Aliases and supervisor install paths can change
    /// independently of the Podman connection.
    /// New helpers pass the exact identity they need to own. The same write
    /// records a reference, after which another entry cannot take the claim.
    pub(crate) async fn update_recipe_place_state<T: Send + 'static>(
        &self,
        name: &str,
        place: &HostRow,
        claim: Option<&crate::store::PodmanPlaceIdentity>,
        change: impl FnOnce(&Recipe, &mut RecipeState) -> T + Send + 'static,
    ) -> anyhow::Result<Option<T>> {
        self.write_recipe_state(name, Some((place.clone(), claim.cloned())), change)
            .await
    }

    /// Read the definition and update only provider state in one transaction.
    /// Even legacy cleanup without a claim is bound to its observed destination
    /// and SSH mode.
    async fn write_recipe_state<T: Send + 'static>(
        &self,
        name: &str,
        place: Option<(HostRow, Option<crate::store::PodmanPlaceIdentity>)>,
        change: impl FnOnce(&Recipe, &mut RecipeState) -> T + Send + 'static,
    ) -> anyhow::Result<Option<T>> {
        let name = name.to_string();
        self.conn()
            .call("Tensorlake recipe state write task panicked", move |conn| {
                let tx = conn
                    .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                    .context("starting the Tensorlake recipe state write")?;
                if let Some((place, claim)) = place {
                    let (kind, environment, provider, identity, destination, tailscale): (String, Option<String>, Option<String>, String, Option<String>, bool) = tx.query_row(
                        "SELECT kind, tensorlake_sandbox, environment_provider, entry_uuid, destination, tailscale FROM hosts WHERE id = ?1",
                        [place.id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?)),
                    ).context("the container place was removed before its ownership could be recorded")?;
                    let kind = crate::store::HostKind::from_columns(&kind, environment.as_deref(), provider.as_deref())?;
                    anyhow::ensure!(kind.can_host_environments() && kind == place.kind && identity == place.entry_uuid
                        && destination == place.destination && tailscale == place.tailscale,
                        "the container place changed before its ownership could be recorded; retry at the current place");
                    if let Some(claim) = claim {
                        anyhow::ensure!(
                            crate::store::has_podman_place_claim(&tx, &place, &claim)?,
                            "This container host needs a fresh Podman check before the build can start. Press Refresh in Settings → Containers and try again."
                        );
                    }
                }
                let row: Option<(String, String)> = tx
                    .query_row(
                        "SELECT spec_json, state_json FROM tensorlake_recipes WHERE name = ?1",
                        [&name],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()
                    .context("reading a Tensorlake recipe")?;
                let Some((spec, state)) = row else {
                    return Ok(None);
                };
                let spec = decode_spec(&name, &spec)?;
                let mut state = decode_state(&name, &state)?;
                let result = change(&spec, &mut state);
                state.prune_tensorlake_keys();
                let json =
                    serde_json::to_string(&state).context("encoding Tensorlake build state")?;
                tx.execute(
                    "UPDATE tensorlake_recipes SET state_json = ?2 WHERE name = ?1",
                    rusqlite::params![name, json],
                )
                .context("storing Tensorlake build state")?;
                tx.commit()
                    .context("committing the Tensorlake build state")?;
                Ok(Some(result))
            })
            .await
    }
}

/// Name/kind admission belongs to the same transaction that saves the recipe;
/// a separate catalog preflight would race deletion on another connection.
/// The check itself is shared with ordinary SSH host credential saves.
fn check_credentials(conn: &Connection, spec: &Recipe) -> anyhow::Result<Option<Refusal>> {
    Ok(crate::credentials::check_references(
        conn,
        spec.claude.as_ref(),
        spec.codex.as_ref(),
        spec.github_token_credential.as_deref(),
    )?
    .map(|reason| Refusal::Invalid(reason.into())))
}

/// Why a recipe write did not happen. Each maps to one HTTP status and a
/// user-facing message in [`refusal_response`].
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// Create: a recipe of that name exists already.
    Exists,
    /// Update or delete: no recipe has that name.
    Missing,
    /// The name or definition fails validation; the message says why.
    Invalid(String),
    /// Sandbox cleanup has claimed this base on the running helm.
    SnapshotDeleting(&'static str),
    /// Delete: these hosts use the recipe, all of them, from one read.
    InUse(Vec<RecipeHost>),
    /// The final transaction still sees ownership on these providers.
    Cleanup(Vec<farhelm_proto::ProviderKind>),
}

/// Every host that uses the recipe named `name`, in registry order.
///
/// Delete asks twice: at admission, before anything is cancelled, and again
/// inside the deleting transaction, so a host cannot start using the recipe
/// between the check and the delete. Both ask here so the two refusals can't
/// disagree about what counts as use.
///
/// A host uses a recipe when its `tensorlake_recipe` column names it (schema
/// 71). That column is a plain name with no foreign key, so this query is the
/// whole rule. It asks nothing about the host's state: a suspended host reads
/// the recipe again when it resumes, and an offline, unfinished or
/// session-owned one still names it.
fn hosts_using_recipe(conn: &Connection, name: &str) -> anyhow::Result<Vec<RecipeHost>> {
    let mut statement = conn
        .prepare(
            "SELECT id, kind, destination, alias, tensorlake_sandbox, environment_provider
             FROM hosts WHERE tensorlake_recipe = ?1 ORDER BY id",
        )
        .context("reading the hosts that use a recipe")?;
    let rows = statement
        .query_map([name], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, Option<String>>(5)?,
            ))
        })
        .context("reading the hosts that use a recipe")?
        .collect::<Result<Vec<_>, _>>()
        .context("reading the hosts that use a recipe")?;
    rows.into_iter()
        .map(|(id, kind, destination, alias, environment, provider)| {
            // A row this build cannot decode fails the delete. Leaving it out
            // would hide a host that still blocks it.
            let kind = HostKind::from_columns(&kind, environment.as_deref(), provider.as_deref())?;
            Ok(RecipeHost {
                id,
                name: crate::aggregate::host_display_name(
                    kind,
                    destination.as_deref(),
                    alias.as_deref(),
                    environment.as_deref(),
                ),
            })
        })
        .collect()
}

impl Recipe {
    /// Only an explicit snapshot base depends on an existing snapshot ID.
    /// Saves and cleanup must agree on which ID that is.
    #[warn(clippy::wildcard_enum_match_arm)]
    fn snapshot_base(&self) -> Option<&str> {
        match &self.base {
            RecipeBase::TensorlakeSnapshot { snapshot_id } => Some(snapshot_id),
            RecipeBase::ManagedUbuntu
            | RecipeBase::TensorlakeImage { .. }
            | RecipeBase::ContainerImage { .. } => None,
        }
    }
}

impl RecipeState {
    /// A sweep needs to keep both layers. A retired layer still has an
    /// owner but can be deleted (R-NX86K).
    fn is_current_snapshot(&self, id: &str) -> bool {
        self.snapshot.as_ref().is_some_and(|built| built.id == id)
            || self
                .prepared
                .as_ref()
                .is_some_and(|prepared| prepared.id == id)
    }

    /// Refuse a snapshot owned by a recipe or claimed by sandbox cleanup
    /// inside the save transaction. If both apply, name the owner (R-REK0H).
    ///
    /// Rebuilding or deleting a recipe can delete any of its snapshots,
    /// including a retired one. A recipe built on one would lose its base
    /// when the owner moves on. That includes the owner's own recipe.
    fn snapshot_refusal(
        conn: &Connection,
        spec: &Recipe,
        claims: &SnapshotDeletionClaims,
    ) -> anyhow::Result<Option<Refusal>> {
        let Some(snapshot_id) = spec.snapshot_base() else {
            return Ok(None);
        };
        let mut stmt = conn
            .prepare("SELECT name, state_json FROM tensorlake_recipes ORDER BY name")
            .context("preparing the Tensorlake build state read")?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .context("reading Tensorlake build state")?
            .collect::<Result<Vec<_>, _>>()
            .context("reading Tensorlake build state")?;
        for (owner, json) in rows {
            let state = decode_state(&owner, &json)?;
            if state.is_current_snapshot(snapshot_id)
                || state.retired_snapshots.iter().any(|id| id == snapshot_id)
            {
                return Ok(Some(Refusal::Invalid(format!(
                    "snapshot {snapshot_id} is the one Farhelm built for recipe {owner}, and Farhelm deletes it when that recipe is rebuilt or deleted; use recipe {owner} for these hosts, or a snapshot of your own"
                ))));
            }
        }
        Ok(claims.refusal(snapshot_id).map(Refusal::SnapshotDeleting))
    }
}

/// Seconds since the epoch for recipe timestamps and durable create settle
/// deadlines. A clock before the epoch records 0 rather than failing the
/// write, as launch templates do.
pub(crate) fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

/// Only the desktop listing should show the JSON diagnostic (R-W991D).
/// Agent requests read the same rows to resolve templates and can print
/// the entire error chain. Keep the decoder out of Display and source.
#[derive(Debug, thiserror::Error)]
#[error("Recipe {name:?} has {part} this version of Farhelm cannot read")]
pub(crate) struct UnreadableRecipe {
    name: String,
    part: &'static str,
    diagnostic: serde_json::Error,
}

/// Identify the failed definition even when it is one row of a listing.
fn decode_spec(name: &str, json: &str) -> anyhow::Result<Recipe> {
    // Keep older definitions readable without applying today's entire save
    // validator. Making size optional must still reject a missing allocation
    // for a base that can launch a sandbox, including on the agent path.
    serde_json::from_str::<Recipe>(json)
        .and_then(|recipe| {
            recipe
                .base
                .check_recipe_size(recipe.size)
                .map_err(<serde_json::Error as serde::de::Error>::custom)?;
            Ok(recipe)
        })
        .map_err(|diagnostic| {
            UnreadableRecipe {
                name: name.into(),
                part: "a definition",
                diagnostic,
            }
            .into()
        })
}

impl HelmStore {
    /// Every stored recipe's definition, ordered by name, for tests that
    /// check what a save stored. The recipe list also needs build state,
    /// so it uses `tensorlake_recipe_rows`.
    ///
    /// A row that does not decode is an error, not skipped: names are unique
    /// and immutable, so a recipe missing from the list would keep its name
    /// taken with no way to see why. Rows are written only through
    /// [`Recipe::saved`], so this takes a hand edit or a downgrade.
    #[cfg(test)]
    pub(crate) async fn tensorlake_recipes(&self) -> anyhow::Result<Vec<(String, Recipe)>> {
        self.conn()
            .call("Tensorlake recipe read task panicked", |conn| {
                let mut stmt = conn
                    .prepare("SELECT name, spec_json FROM tensorlake_recipes ORDER BY name")
                    .context("preparing the Tensorlake recipe read")?;
                let rows = stmt
                    .query_map([], |row| {
                        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                    })
                    .context("reading Tensorlake recipes")?
                    .collect::<Result<Vec<_>, _>>()
                    .context("reading Tensorlake recipes")?;
                rows.into_iter()
                    .map(|(name, json)| {
                        let spec = decode_spec(&name, &json)?;
                        Ok((name, spec))
                    })
                    .collect()
            })
            .await
    }

    /// Decide on one listed snapshot and claim it before releasing the store
    /// connection. A concurrent save can't slip between this read and the
    /// claim. For the configuration import gap, see R-NEGBF.
    ///
    /// Construct the guard in the closure. The blocking read can outlive
    /// its caller, in which case dropping its result must settle the claim.
    pub(crate) async fn claim_tensorlake_snapshot_for_delete(
        &self,
        claims: &SnapshotDeletionClaims,
        id: &str,
        protection: SnapshotProtection,
    ) -> anyhow::Result<SnapshotClaim> {
        let claims = claims.clone();
        let id = id.to_owned();
        self.conn()
            .call("Tensorlake snapshot claim task panicked", move |conn| {
                let context = "reading recipes for snapshot cleanup";
                let mut stmt = conn
                    .prepare(match protection {
                        SnapshotProtection::Bases => {
                            "SELECT name, spec_json FROM tensorlake_recipes"
                        }
                        SnapshotProtection::BasesAndCurrent => {
                            "SELECT name, spec_json, state_json FROM tensorlake_recipes"
                        }
                    })
                    .context(context)?;
                let mut rows = stmt.query([]).context(context)?;
                let mut spare = false;
                // Even a match doesn't end the read. Any unreadable row
                // must stop the sweep and leave it listed for a retry.
                while let Some(row) = rows.next().context(context)? {
                    let name: String = row.get(0).context(context)?;
                    let recipe = decode_spec(&name, &row.get::<_, String>(1).context(context)?)?;
                    spare |= recipe.snapshot_base() == Some(id.as_str());
                    if let SnapshotProtection::BasesAndCurrent = protection {
                        let state =
                            decode_state(&name, &row.get::<_, String>(2).context(context)?)?;
                        spare |= state.is_current_snapshot(&id);
                    }
                }
                Ok(if spare {
                    SnapshotClaim::Spared
                } else {
                    SnapshotClaim::Claimed(claims.claim(id))
                })
            })
            .await
    }

    /// Fixture setup without a running helm or competing cleanup.
    #[cfg(test)]
    pub(crate) async fn create_tensorlake_recipe(
        &self,
        name: String,
        save: RecipeSave,
    ) -> anyhow::Result<Result<Recipe, Refusal>> {
        self.create_tensorlake_recipe_with_claims(name, save, &SnapshotDeletionClaims::default())
            .await
    }

    /// Store a new recipe named `name`, refusing a name that is invalid or
    /// already taken. Writes `spec_json` only; `state_json` takes its empty
    /// default.
    async fn create_tensorlake_recipe_with_claims(
        &self,
        name: String,
        save: RecipeSave,
        claims: &SnapshotDeletionClaims,
    ) -> anyhow::Result<Result<Recipe, Refusal>> {
        let claims = claims.clone();
        if let Err(reason) = check_recipe_name(&name) {
            return Ok(Err(Refusal::Invalid(reason.to_string())));
        }
        let spec = match Recipe::saved(save) {
            Ok(spec) => spec,
            Err(reason) => return Ok(Err(Refusal::Invalid(reason))),
        };
        let json = serde_json::to_string(&spec).context("encoding a Tensorlake recipe")?;
        let now = now_secs();
        self.conn()
            .call("Tensorlake recipe create task panicked", move |conn| {
                let tx =
                    conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
                if let Some(refusal) = check_credentials(&tx, &spec)? {
                    return Ok(Err(refusal));
                }
                if let Some(refusal) = RecipeState::snapshot_refusal(&tx, &spec, &claims)? {
                    return Ok(Err(refusal));
                }
                let inserted = tx
                    .execute(
                        "INSERT INTO tensorlake_recipes (name, spec_json, created_at, updated_at)
                         VALUES (?1, ?2, ?3, ?3)
                         ON CONFLICT (name) DO NOTHING",
                        rusqlite::params![name, json, now],
                    )
                    .context("storing a Tensorlake recipe")?;
                tx.commit()
                    .context("committing the Tensorlake recipe create")?;
                Ok(if inserted == 0 {
                    Err(Refusal::Exists)
                } else {
                    Ok(spec)
                })
            })
            .await
    }

    /// Fixture edit without competing cleanup. Tests racing a save against
    /// deletion need the claims from that helm instead.
    #[cfg(test)]
    pub(crate) async fn update_tensorlake_recipe(
        &self,
        name: String,
        save: RecipeSave,
    ) -> anyhow::Result<Result<Recipe, Refusal>> {
        self.update_tensorlake_recipe_with_claims(name, save, &SnapshotDeletionClaims::default())
            .await
    }

    /// Replace the definition of the existing recipe `name` with `save`.
    /// An omitted size on a container-only base keeps the last saved size.
    ///
    /// Credential references are admitted in the same immediate transaction as
    /// the write. Only `spec_json` and `updated_at` change; the build state in `state_json`
    /// is never part of this statement, so an edit cannot clobber it.
    async fn update_tensorlake_recipe_with_claims(
        &self,
        name: String,
        save: RecipeSave,
        claims: &SnapshotDeletionClaims,
    ) -> anyhow::Result<Result<Recipe, Refusal>> {
        let claims = claims.clone();
        let now = now_secs();
        self.conn()
            .call("Tensorlake recipe update task panicked", move |conn| {
                let tx = conn
                    .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                    .context("starting the Tensorlake recipe update")?;
                let stored: Option<String> = tx
                    .query_row(
                        "SELECT spec_json FROM tensorlake_recipes WHERE name = ?1",
                        [&name],
                        |row| row.get(0),
                    )
                    .optional()
                    .context("reading a Tensorlake recipe")?;
                let Some(stored) = stored else {
                    return Ok(Err(Refusal::Missing));
                };
                let previous = decode_spec(&name, &stored)?;
                let mut spec = match Recipe::saved(save) {
                    Ok(spec) => spec,
                    Err(reason) => return Ok(Err(Refusal::Invalid(reason))),
                };
                // Only a container-only edit can omit size. Validate first so
                // an old value cannot stand in for a required choice.
                spec.size = spec.size.or(previous.size);
                if let Some(refusal) = check_credentials(&tx, &spec)? {
                    return Ok(Err(refusal));
                }
                if let Some(refusal) = RecipeState::snapshot_refusal(&tx, &spec, &claims)? {
                    return Ok(Err(refusal));
                }
                let json = serde_json::to_string(&spec).context("encoding a Tensorlake recipe")?;
                tx.execute(
                    "UPDATE tensorlake_recipes SET spec_json = ?2, updated_at = ?3 WHERE name = ?1",
                    rusqlite::params![name, json, now],
                )
                .context("storing a Tensorlake recipe")?;
                tx.commit()
                    .context("committing the Tensorlake recipe update")?;
                Ok(Ok(spec))
            })
            .await
    }

    /// Resolve the current value for setup without ever serializing it into a
    /// recipe. A deleted or wrong-kind identity refuses setup with fixed text.
    pub(crate) async fn resolve_endpoint(
        &self,
        endpoint: StoredEndpoint,
    ) -> anyhow::Result<ResolvedEndpoint> {
        self.conn()
            .call("resolve endpoint credential", move |conn| {
                let value = match endpoint.token_credential {
                    Some(name) => Some(
                        crate::credentials::secret(
                            conn,
                            &name,
                            farhelm_proto::credentials::CredentialKind::EndpointToken,
                        )?
                        .ok_or_else(|| {
                            anyhow::anyhow!("the recipe's API endpoint credential no longer exists")
                        })?,
                    ),
                    None => None,
                };
                Ok(ResolvedEndpoint {
                    base_url: endpoint.base_url,
                    token: value.as_ref().map(|(secret, _, _)| secret.clone()),
                    revision: value.as_ref().map(|(_, revision, _)| *revision),
                    incarnation: value.map(|(_, _, incarnation)| incarnation),
                })
            })
            .await
    }

    /// Reject a missing or used recipe before reserving its name. Even a
    /// short-lived deletion guard would exclude a configuration import.
    /// These local checks cannot replace the final transaction's checks.
    pub(crate) async fn recipe_delete_refusal(
        &self,
        name: String,
    ) -> anyhow::Result<Option<Refusal>> {
        self.conn()
            .call("Tensorlake recipe read task panicked", move |conn| {
                let users = hosts_using_recipe(conn, &name)?;
                if !users.is_empty() {
                    return Ok(Some(Refusal::InUse(users)));
                }
                let exists = recipe_exists(conn, &name)?;
                Ok((!exists).then_some(Refusal::Missing))
            })
            .await
    }

    /// Never forget a recipe while a host uses it or any provider still
    /// records ownership. Recheck both in the deleting transaction. The
    /// route's earlier reads predate cancellation of any active jobs.
    pub(crate) async fn delete_tensorlake_recipe(
        &self,
        name: String,
    ) -> anyhow::Result<Result<(), Refusal>> {
        self.conn()
            .call("Tensorlake recipe delete task panicked", move |conn| {
                let tx = conn
                    .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                    .context("starting the Tensorlake recipe delete")?;
                let users = hosts_using_recipe(&tx, &name)?;
                if !users.is_empty() {
                    return Ok(Err(Refusal::InUse(users)));
                }
                let state: Option<String> = tx
                    .query_row(
                        "SELECT state_json FROM tensorlake_recipes WHERE name = ?1",
                        [&name],
                        |row| row.get(0),
                    )
                    .optional()
                    .context("reading Tensorlake build state")?;
                if let Some(state) = state {
                    let mut providers = Vec::new();
                    for place in decode_state(&name, &state)?.recorded_places() {
                        let provider = place.provider();
                        if !providers.contains(&provider) {
                            providers.push(provider);
                        }
                    }
                    if !providers.is_empty() {
                        return Ok(Err(Refusal::Cleanup(providers)));
                    }
                }
                let deleted = tx
                    .execute("DELETE FROM tensorlake_recipes WHERE name = ?1", [&name])
                    .context("deleting a Tensorlake recipe")?;
                if deleted == 0 {
                    return Ok(Err(Refusal::Missing));
                }
                tx.commit()
                    .context("committing the Tensorlake recipe delete")?;
                Ok(Ok(()))
            })
            .await
    }
}

// ---------------------------------------------------------------------------
// Routes
// ---------------------------------------------------------------------------

/// The HTTP answer for a refused write. The messages are shown to the user
/// as they are, and none quotes a token. The one refusal that is not prose is
/// a Delete of a recipe in use: its body lists every host ([`RecipeInUse`]),
/// under a header that tells the client so.
pub(crate) fn refusal_response(name: &str, refusal: Refusal) -> Response {
    match refusal {
        Refusal::Exists => (
            StatusCode::CONFLICT,
            format!("a recipe named {name} already exists"),
        )
            .into_response(),
        Refusal::Missing => (StatusCode::NOT_FOUND, "no recipe has that name").into_response(),
        Refusal::Invalid(reason) => (StatusCode::BAD_REQUEST, reason).into_response(),
        Refusal::SnapshotDeleting(reason) => (StatusCode::CONFLICT, reason).into_response(),
        Refusal::InUse(hosts) => (
            StatusCode::CONFLICT,
            [(
                farhelm_proto::http::RECIPE_IN_USE_HEADER,
                farhelm_proto::http::RECIPE_IN_USE,
            )],
            Json(RecipeInUse { hosts }),
        )
            .into_response(),
        Refusal::Cleanup(providers) => (
            StatusCode::CONFLICT,
            format!(
                "Recipe {name} still needs cleanup on {}. Try deleting it again.",
                providers
                    .into_iter()
                    .map(crate::environment::cleanup_provider_name)
                    .collect::<Vec<_>>()
                    .join(" and ")
            ),
        )
            .into_response(),
    }
}

/// Keep database diagnostics local. The listing handles undecodable
/// recipe rows separately (R-W991D).
pub(crate) fn storage_failure(action: &'static str, error: anyhow::Error) -> Response {
    tracing::warn!("Tensorlake recipes: could not {action}: {error:#}");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        format!("could not {action}"),
    )
        .into_response()
}

/// Preserve the recipe API's 400 even for type errors that axum maps to 422.
fn malformed_body(error: JsonRejection) -> Response {
    (
        StatusCode::BAD_REQUEST,
        farhelm_proto::text::escaped(&error.body_text()),
    )
        .into_response()
}

/// The catalog keeps snapshot details even when Settings has no account row.
fn full_view(state: &AppState, name: &str, spec: &Recipe, build: &RecipeState) -> RecipeView {
    let (details, cleanup_pending) = state.recipe_builds().account_view(name, build);
    spec.view(name, details, cleanup_pending)
}

/// The current full view of recipe `name`, answered as JSON, or the refusal
/// for a recipe that is gone.
pub(crate) async fn view_response(state: &AppState, name: &str, status: StatusCode) -> Response {
    match state.store.tensorlake_recipe_row(name).await {
        Ok(Some((spec, build))) => {
            (status, Json(full_view(state, name, &spec, &build))).into_response()
        }
        Ok(None) => refusal_response(name, Refusal::Missing),
        Err(error) => storage_failure("read the Tensorlake recipe", error),
    }
}

/// `GET /api/tensorlake/recipes`: every recipe, by name, without secrets,
/// with its snapshot and build status. Local only; never calls Tensorlake.
pub(crate) async fn list_recipes(State(state): State<Arc<AppState>>) -> Response {
    match state.store.tensorlake_recipe_rows().await {
        Ok(rows) => Json(RecipesView {
            recipes: rows
                .iter()
                .map(|(name, spec, build)| full_view(&state, name, spec, build))
                .collect(),
        })
        .into_response(),
        Err(error) => match error.downcast_ref::<UnreadableRecipe>() {
            Some(row) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                farhelm_proto::text::escaped(&format!("{row}: {}", row.diagnostic)),
            )
                .into_response(),
            None => storage_failure("read Tensorlake recipes", error),
        },
    }
}

/// `POST /api/tensorlake/recipes`: create a recipe. 409 when the name is
/// taken or cleanup has claimed the base, 400 for an invalid name or definition.
/// On success, return the stored recipe's view and bump the invalidation
/// feed so the UI channel pushes the new catalog. Saving never starts a build.
pub(crate) async fn create_recipe(
    State(state): State<Arc<AppState>>,
    body: Result<Json<CreateRecipe>, JsonRejection>,
) -> Response {
    let Json(CreateRecipe { name, recipe }) = match body {
        Ok(recipe) => recipe,
        Err(error) => return malformed_body(error),
    };
    match state
        .store
        .create_tensorlake_recipe_with_claims(
            name.clone(),
            recipe,
            &state.recipe_builds().snapshot_claims,
        )
        .await
    {
        Ok(Ok(spec)) => {
            state.manager.events().bump();
            Json(full_view(&state, &name, &spec, &RecipeState::default())).into_response()
        }
        Ok(Err(refusal)) => refusal_response(&name, refusal),
        Err(error) => storage_failure("save the Tensorlake recipe", error),
    }
}

/// `PUT /api/tensorlake/recipes/{name}`: replace an existing recipe's
/// definition. 404 when no recipe has the name, 409 for a base claimed by
/// sandbox cleanup. A PUT never creates.
///
/// Saves only change the definition. Current snapshots remain usable until
/// their replacement build succeeds, and already-retired snapshots wait for
/// the next build or recipe deletion to retry cleanup.
///
/// A recipe being deleted is refused with 409, as its Build is. A Delete can
/// answer that its deletion carries on while the recipe is still listed (see
/// [`delete_recipe`]), and a save accepted then would be lost without a word
/// when the cleanup removes the row.
pub(crate) async fn update_recipe(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
    body: Result<Json<RecipeSave>, JsonRejection>,
) -> Response {
    let Json(save) = match body {
        Ok(save) => save,
        Err(error) => return malformed_body(error),
    };
    if state.recipe_builds().is_deleting(&name) {
        return (
            StatusCode::CONFLICT,
            format!("recipe {name} is being deleted"),
        )
            .into_response();
    }
    match state
        .store
        .update_tensorlake_recipe_with_claims(
            name.clone(),
            save,
            &state.recipe_builds().snapshot_claims,
        )
        .await
    {
        Ok(Ok(_)) => {
            state.manager.events().bump();
            view_response(&state, &name, StatusCode::OK).await
        }
        Ok(Err(refusal)) => refusal_response(&name, refusal),
        Err(error) => storage_failure("save the Tensorlake recipe", error),
    }
}

/// Explicit consent is scoped to the recipe named by this Delete request.
/// Ordinary callers send no query option and retain any unanswered capture.
#[derive(serde::Deserialize)]
pub(crate) struct RecipeDeleteQuery {
    #[serde(default)]
    forget_missing_captures: bool,
}

/// `DELETE /api/tensorlake/recipes/{name}`: the compatibility route deletes
/// the one shared recipe across all places, answering within the host reply
/// bound (`crate::sessions::HOST_REPLY_BOUND`) counted from here.
///
/// Admission excludes new builds and source users before either provider
/// cleans resources. Partial failure names each provider that failed and
/// retains the row and remaining ownership. An empty Tensorlake side needs
/// no cloud credentials for Podman cleanup.
///
/// Unbounded, the cleanup could hold the GUI's one-at-a-time channel far past
/// its watchdog (R-FECK4): it waits for a cancelled
/// build or preparation to stop, and a sandbox create in flight is never
/// cancelled, which the Tensorlake client allows ten minutes; it then sweeps
/// Tensorlake sandboxes and snapshots one call at a time and removes Podman
/// images over SSH at each container host in turn. So the work runs on a task
/// of its own (which also keeps it going if the caller leaves), and a cleanup
/// still running at the bound gets a 504 saying the deletion carries on. A
/// late success deletes the row and bumps the feed, so the recipe leaves the
/// list; a late failure keeps the row and reaches only the helm's log, and a
/// second Delete runs the cleanup again and answers its reason. Until the
/// cleanup ends, a save of the recipe is refused ([`update_recipe`]).
/// Decided by the GPUI migration's orchestrator on 2026-11-15.
///
/// The refusals its admission gives come from local state alone, so they
/// answer at once, never as the 504. No lookup before the cleanup starts
/// waits on Tensorlake or a host, so there is no separate, shorter bound
/// before admission; the local reads are not bounded themselves and take
/// milliseconds in practice. An absent image from an unanswered Podman
/// capture asks for explicit consent before the helm forgets its ownership.
///
/// So do leftovers at Tensorlake that no saved key can confirm, with a marker
/// and a question of their own. That consent is the optional body, because it
/// names every entry it covers ([`farhelm_proto::tensorlake::ForgetEntries`]).
/// A request can carry both consents.
pub(crate) async fn delete_recipe(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
    Query(query): Query<RecipeDeleteQuery>,
    body: axum::body::Bytes,
) -> Response {
    // Read by hand, because an empty body is the ordinary Delete whatever
    // content type a client declares for it. Anything else must be a consent
    // this helm understands: reading a broken one as none would ask the user
    // a question they have already answered.
    let forget = if body.is_empty() {
        Vec::new()
    } else {
        match serde_json::from_slice::<ForgetEntries>(&body) {
            Ok(consent) => consent.forget,
            Err(error) => {
                let error = farhelm_proto::text::escaped(&error.to_string());
                return (
                    StatusCode::BAD_REQUEST,
                    format!("the list of what to forget is malformed: {error}"),
                )
                    .into_response();
            }
        }
    };
    let timed_out = format!(
        "recipe {name}'s cleanup did not finish within {} seconds; the deletion carries on, and \
         the recipe leaves the recipe list once it is deleted; if it is still listed later, delete \
         it again to see why",
        crate::sessions::HOST_REPLY_BOUND.as_secs()
    );
    crate::sessions::within_host_reply_bound_saying(
        delete_recipe_owned(state, name, query, forget),
        timed_out,
    )
    .await
}

/// Keep deletion admission through job cancellation and every confirmed
/// cleanup even if the HTTP caller disappears during a remote command, or
/// [`delete_recipe`] has already answered that the deletion carries on.
async fn delete_recipe_owned(
    state: Arc<AppState>,
    name: String,
    query: RecipeDeleteQuery,
    forget: Vec<RecordedEntry>,
) -> Response {
    // Admission: refuse what local state already refuses, then take the
    // shared deletion admission. An unknown recipe (404), one a host uses
    // (409), one already being deleted (409) and a Delete that overlapped a
    // configuration import (409, R-DRTZS) are refused here, before anything is
    // cancelled. Nothing in this part waits on Tensorlake or a host, which is
    // what lets these refusals reach the user before the reply bound rather
    // than as its 504.
    //
    // A recipe in use is refused before deleting anything at any place: hosts
    // started from its snapshot keep working without it, but the user asked
    // for nothing to change while the refusal stands.
    let builds = Arc::clone(state.recipe_builds());
    // Noted before the first wait: the user asked to delete the recipe that
    // has this name now, not one an import puts there in the meantime.
    let imports_seen = builds.import_generation();
    let registration = state.provisioning.exclude_registration().await;
    match state.store.recipe_delete_refusal(name.clone()).await {
        Ok(None) => {}
        Ok(Some(refusal)) => return refusal_response(&name, refusal),
        Err(error) => return storage_failure("delete the recipe", error),
    }
    let mut guard = match builds.begin_delete(&name, imports_seen, state.manager.events()) {
        Ok(guard) => guard
            .with_missing_capture_consent(query.forget_missing_captures)
            .with_forget_consent(forget),
        Err(refusal) => {
            state.manager.events().bump();
            return cleanup_refusal_response(&name, refusal);
        }
    };
    // Registrations now see the deletion guard. Holding their lock over
    // cleanup would stall other recipes behind remote provider calls.
    drop(registration);
    // Read the previous observation after taking admission. A Delete that
    // just finished may have saved it while this request was arriving.
    let recipe_state = match state.store.tensorlake_recipe_state(&name).await {
        Ok(Some(recipe_state)) => recipe_state,
        Ok(None) => return refusal_response(&name, Refusal::Missing),
        Err(error) => return storage_failure("delete the recipe", error),
    };
    if !query.forget_missing_captures && recipe_state.needs_capture_consent() {
        return capture_confirmation_response();
    }
    // The cleanup: from here on the wait is on Tensorlake and container hosts.
    let cleaned = state
        .manager
        .providers()
        .clean_recipe(&name, &mut guard)
        .await;
    if let Err(error) = cleaned {
        // Release admission before the bump, as the success path does: a
        // client reacting to the bump may send the Delete again at once.
        drop(guard);
        state.manager.events().bump();
        if error.is::<UnconfirmedImageCapture>() {
            return capture_confirmation_response();
        }
        if let Some(unconfirmed) = error.downcast_ref::<RecipeCleanupUnconfirmed>() {
            // The reply is data for the app. If it comes after the reply
            // bound, this line is the only place that says why in words.
            tracing::warn!(recipe = %name, entries = ?unconfirmed.entries, "recipe not deleted: {unconfirmed}");
            return forget_offer(unconfirmed);
        }
        return crate::http_error(error);
    }
    let deleted = state.store.delete_tensorlake_recipe(name.clone()).await;
    drop(guard);
    state.manager.events().bump();
    match deleted {
        Ok(Ok(())) => Json(serde_json::json!({})).into_response(),
        Ok(Err(refusal)) => {
            // Cleanup can outlast the reply bound, and then the log is the
            // only place this shows. The late-failure line quotes just the
            // body, which lists hosts but names neither recipe nor reason.
            if let Refusal::InUse(hosts) = &refusal {
                tracing::warn!(
                    recipe = %name,
                    hosts = hosts.len(),
                    "recipe not deleted: hosts started using it during cleanup"
                );
            }
            refusal_response(&name, refusal)
        }
        Err(error) => storage_failure("delete the recipe", error),
    }
}

/// Use the same helm-only marker for a current observation and for a retry
/// whose preceding Delete saved that observation after its reply timed out.
fn capture_confirmation_response() -> Response {
    use farhelm_proto::http::{
        RECIPE_CAPTURE_CONFIRMATION_HEADER, RECIPE_CAPTURE_CONFIRMATION_REQUIRED,
    };
    (
        StatusCode::CONFLICT,
        [(RECIPE_CAPTURE_CONFIRMATION_HEADER, RECIPE_CAPTURE_CONFIRMATION_REQUIRED)],
        "The outcome of a Podman image capture is unknown. An image could still appear after this recipe is deleted.",
    )
        .into_response()
}

/// The marked 409 that lets the app ask whether to forget what no saved key
/// can confirm. Its body lists those entries, for the question to name and the
/// consent to send back.
fn forget_offer(unconfirmed: &RecipeCleanupUnconfirmed) -> Response {
    use farhelm_proto::http::{TENSORLAKE_FORGET_HEADER, TENSORLAKE_FORGET_OFFERED};
    (
        StatusCode::CONFLICT,
        [(TENSORLAKE_FORGET_HEADER, TENSORLAKE_FORGET_OFFERED)],
        Json(farhelm_proto::tensorlake::UnconfirmedCleanup {
            reason: unconfirmed.reason.clone(),
            entries: unconfirmed.entries.clone(),
        }),
    )
        .into_response()
}

/// A refused admission leaves every provider untouched.
fn cleanup_refusal_response(name: &str, refusal: DeleteAdmissionRefusal) -> Response {
    match refusal {
        DeleteAdmissionRefusal::Deleting => (
            StatusCode::CONFLICT,
            format!("recipe {name} is already being deleted"),
        )
            .into_response(),
        DeleteAdmissionRefusal::ConfigImport => (
            StatusCode::CONFLICT,
            crate::environment::build::CONFIG_IMPORT_OVERLAP,
        )
            .into_response(),
    }
}

/// Fixtures other modules' tests use to put a recipe in a store.
#[cfg(test)]
pub(crate) mod tests_support {
    use super::*;
    use farhelm_proto::recipes::RecipeSize;

    /// A small valid Ubuntu recipe, with packages to witness layer preservation.
    pub(crate) fn save() -> RecipeSave {
        RecipeSave {
            label: None,
            size: Some(RecipeSize {
                cpus: 2,
                memory_gb: 4,
                disk_gb: 20,
            }),
            base: RecipeBase::ManagedUbuntu,
            packages: vec!["git".into(), "ripgrep".into()],
            claude: None,
            codex: None,
            github_token_credential: None,
            tunnels: vec![],
        }
    }

    /// Create the recipe `name` from [`save`], failing the test otherwise.
    pub(crate) async fn create(store: &HelmStore, name: &str) {
        assert!(
            store
                .create_tensorlake_recipe(name.to_string(), save())
                .await
                .expect("store the recipe")
                .is_ok(),
            "creating {name} must succeed"
        );
    }

    /// Create the recipe `name` on the user's own snapshot `snapshot_id`.
    pub(crate) async fn create_on_snapshot(store: &HelmStore, name: &str, snapshot_id: &str) {
        let recipe = RecipeSave {
            base: RecipeBase::TensorlakeSnapshot {
                snapshot_id: snapshot_id.to_string(),
            },
            ..save()
        };
        assert!(
            store
                .create_tensorlake_recipe(name.to_string(), recipe)
                .await
                .expect("store the recipe")
                .is_ok(),
            "creating {name} on {snapshot_id} must succeed"
        );
    }

    /// Leave a real recipe in the catalog with a build record this helm
    /// cannot decode. A lookup that skips unreadable rows would lose its name.
    pub(crate) async fn break_build_state(store: &HelmStore, name: &str) {
        let recipe = name.to_owned();
        store
            .conn()
            .call("break the recipe's build record", move |conn| {
                let changed = conn.execute(
                    "UPDATE tensorlake_recipes SET state_json = 'null' WHERE name = ?1",
                    [recipe],
                )?;
                assert_eq!(changed, 1);
                Ok(())
            })
            .await
            .unwrap();
        assert!(store.tensorlake_recipe_state(name).await.is_err());
    }

    /// Put `spec` in the stored row of recipe `name` and return what was
    /// there. A definition that doesn't decode (`{}`) stands for one that
    /// another version of Farhelm wrote; putting the old one back repairs it.
    pub(crate) async fn replace_spec(store: &HelmStore, name: &str, spec: &str) -> String {
        let (name, spec) = (name.to_string(), spec.to_string());
        store
            .conn()
            .call("replace a recipe's definition", move |conn| {
                let old = conn.query_row(
                    "SELECT spec_json FROM tensorlake_recipes WHERE name = ?1",
                    [&name],
                    |row| row.get(0),
                )?;
                conn.execute(
                    "UPDATE tensorlake_recipes SET spec_json = ?2 WHERE name = ?1",
                    [&name, &spec],
                )?;
                Ok(old)
            })
            .await
            .expect("replace the stored definition")
    }
}

#[cfg(test)]
#[path = "recipes_tests.rs"]
mod tests;
