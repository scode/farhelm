//! Provider identity, lifecycle policy and live host views shared by the helm and UI.
//!
//! Observations belong to the provider implementation. Decisions that hold for
//! every observation of one provider belong here, with exhaustive matches so a
//! new provider must choose its behavior before it compiles.

use serde::{Deserialize, Serialize};

/// Why Farhelm suspended the environment. Unknown covers both a suspension
/// observed without a request and a saved completion that predates attribution.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SuspendCause {
    User,
    StopAndSuspend,
    Idle,
    #[default]
    Unknown,
}

/// The direction of a lifecycle change still in progress. Resuming includes
/// starting a stopped container, distinguished by the host's `starting` flag.
/// Suspending alone says nothing about whether the provider has stopped billing.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleDirection {
    Suspending,
    Resuming,
}

/// Outbound tunnels on one supervisor connection. The mappings come from
/// the environment's recipe or an ordinary SSH host's own settings.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct TunnelView {
    pub tunnels: Vec<crate::recipes::Tunnel>,
    pub state: TunnelState,
}

/// A connected host can still have failed tunnels. This state describes
/// the listeners, independent of whether the supervisor is reachable.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "phase", rename_all = "snake_case")]
pub enum TunnelState {
    Up,
    Failed {
        reason: String,
    },
    Retrying {
        reason: Option<String>,
        delay_secs: u64,
    },
}

crate::enum_with_all! {
    /// A provider of disposable machines running an ordinary Farhelm supervisor.
    /// The spelling is durable vocabulary for environment bindings and UI choices.
    ///
    /// `ALL` is for shared code that has to do something once per provider
    /// without naming any of them. A provider missing from it would, for one,
    /// not count toward the size a configuration may push to the app.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum ProviderKind {
        Tensorlake,
        Podman,
    }
}

/// The durable location of a provider's artifacts and environments.
/// Host IDs use the helm registry's i64 representation. Keeping the provider
/// inside the place prevents a target from pairing a host with another provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "host", rename_all = "snake_case")]
pub enum Place {
    #[serde(rename = "tensorlake_account")]
    TensorlakeAccount,
    #[serde(rename = "podman_host")]
    PodmanHost(i64),
}

#[warn(clippy::wildcard_enum_match_arm)]
impl Place {
    /// Every place that exists, given the registry's hosts that can hold
    /// containers: the list a caller checks a named place against, or offers.
    ///
    /// Existing says nothing about readiness. An account place is listed
    /// before the account is set up, and a container host whatever its last
    /// Podman check said, because what a launch still needs there is the
    /// launch's own refusal. The caller picks the hosts, so one that only
    /// offers usable places passes the usable hosts.
    ///
    /// Built from [`ProviderKind::ALL`], so a new provider's places are in it
    /// as soon as [`ProviderKind::places`] compiles.
    pub fn all(container_hosts: &[i64]) -> Vec<Place> {
        ProviderKind::ALL
            .iter()
            .flat_map(|provider| provider.places(container_hosts))
            .collect()
    }

    /// Apply a recipe allocation only where it sizes the machine. A
    /// container ignores it even when the recipe also supports sandboxes.
    fn creation_size(
        self,
        size: Option<crate::recipes::RecipeSize>,
    ) -> Option<crate::recipes::RecipeSize> {
        match self {
            Self::TensorlakeAccount => size,
            Self::PodmanHost(_) => None,
        }
    }

    /// A host-backed place retains the registry entry even when unavailable.
    /// Account places need no host lookup. Absence never selects a fallback.
    pub fn host(self) -> Option<i64> {
        match self {
            Self::TensorlakeAccount => None,
            Self::PodmanHost(host) => Some(host),
        }
    }
    /// Accepted container launches update their last-used place independently
    /// of whether they carry a reusable structured agent selection.
    pub fn container_host(self) -> Option<i64> {
        match self {
            Self::TensorlakeAccount => None,
            Self::PodmanHost(host) => Some(host),
        }
    }
    /// The same provider's place on container host `host`, for a place on a
    /// container host; `None` for a place that is not on one. How a launcher
    /// moves a new container to another host without naming the provider.
    pub fn on_container_host(self, host: i64) -> Option<Place> {
        match self {
            Self::TensorlakeAccount => None,
            Self::PodmanHost(_) => Some(Self::PodmanHost(host)),
        }
    }
    /// The same place after its host's ID stopped meaning what it did: an
    /// account place has no host and stays as it is, and a host-backed place
    /// takes the ID `map` gives its old host ID. A configuration import maps
    /// to another helm's registry. Adopting a new identity for a container
    /// host maps that host to nothing, since its entry now names another
    /// installation.
    ///
    /// A host `map` has no entry for (an adopted host, or an environment host
    /// or a place host the bundle never carried) becomes host ID `0`, which no
    /// registry row ever has (R-YQD2C). That keeps the place's provider and keeps it unavailable,
    /// so a container template that pointed at a host the new machine does not
    /// know is refused when applied (R-43XN2) instead of quietly launching somewhere else,
    /// which keeping the source ID could do if the destination happens to have
    /// a different host under that number. The serde format is unchanged.
    pub fn remap_host_id(self, map: impl FnOnce(i64) -> Option<i64>) -> Place {
        match self {
            Self::TensorlakeAccount => Self::TensorlakeAccount,
            Self::PodmanHost(host) => Self::PodmanHost(map(host).unwrap_or(0)),
        }
    }
    /// Provider identity follows the place, including when its host is absent.
    /// Resolving or validating the current host remains the helm's responsibility.
    pub fn provider(self) -> ProviderKind {
        match self {
            Self::TensorlakeAccount => ProviderKind::Tensorlake,
            Self::PodmanHost(_) => ProviderKind::Podman,
        }
    }
    /// The place's part of a pushed entry's key ([`RecipePlaceView::key`]):
    /// the wire `kind`, then the host id for a host-backed place. Distinct per
    /// place, and free of `:` apart from the separator before a host id.
    pub fn key(self) -> String {
        match self {
            Self::TensorlakeAccount => "tensorlake_account".to_owned(),
            Self::PodmanHost(host) => format!("podman_host:{host}"),
        }
    }
}

/// Compute charges for running one environment. Storage can still cost
/// money after suspension and isn't part of this policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunningCost {
    /// The provider charges for compute while the environment runs (rail use in R-K8ZS0).
    BilledWhileRunning,
    /// Keeping the environment running incurs no compute charge from this provider.
    Unbilled,
}

/// The desktop's Stop choice on a session-owned host. A standalone host
/// keeps plain Stop even when it uses the same provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionOwnedStop {
    /// The user can end a session's programs and leave the machine running.
    AllowPlainStop,
    /// Plain Stop would leave the machine billing. Offer the combined action
    /// that suspends the whole machine after the session stops cleanly.
    ReplaceWithStopAndSuspend,
}

/// Whether a failed status read leaves the connection path worth trying.
/// This applies only when the provider could not answer. A successful answer
/// with an unknown state always withholds the dial.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhenStatusUnanswered {
    /// Status uses an independent path. Try the connection, retaining the
    /// provider's explanation if that connection also fails.
    DialAnyway,
    /// Status and connection share a path. Let the normal retry ladder retry
    /// the status read before attempting another connection.
    RetryLater,
}

#[warn(clippy::wildcard_enum_match_arm)]
impl ProviderKind {
    /// Every place this provider can create an environment at, in the order of
    /// `container_hosts`, the hosts that can hold containers. Empty when a
    /// provider that needs a host has none. [`Place::all`] is every provider's.
    pub fn places(self, container_hosts: &[i64]) -> Vec<Place> {
        match self {
            Self::Tensorlake => vec![Place::TensorlakeAccount],
            Self::Podman => container_hosts
                .iter()
                .copied()
                .map(Place::PodmanHost)
                .collect(),
        }
    }

    /// Whether the provider charges for keeping an environment running.
    /// The same policy applies to standalone and session-owned hosts,
    /// even when there are no sessions left.
    pub fn running_cost(self) -> RunningCost {
        match self {
            Self::Tensorlake => RunningCost::BilledWhileRunning,
            Self::Podman => RunningCost::Unbilled,
        }
    }

    /// Whether the helm may freeze an idle environment. This is a separate
    /// decision from cost and from what to do when the user stops a session.
    pub fn auto_suspend_when_idle(self) -> bool {
        match self {
            Self::Tensorlake => true,
            Self::Podman => false,
        }
    }

    /// The desktop and its HTTP route must agree on whether stopping just
    /// the session is an option. Agent-requested Stop has its own contract.
    pub fn session_owned_stop(self) -> SessionOwnedStop {
        match self {
            Self::Tensorlake => SessionOwnedStop::ReplaceWithStopAndSuspend,
            Self::Podman => SessionOwnedStop::AllowPlainStop,
        }
    }

    /// Billed cloud creation uses the account's explicit consent setting.
    pub fn asks_before_creating(self) -> bool {
        match self {
            Self::Tensorlake => true,
            Self::Podman => false,
        }
    }

    /// Whether a missing software layer can be built as part of creation.
    /// Adding a standalone host can start a billed build. A session that
    /// would need one must wait for the user to build it separately.
    fn allows_creation_build(self, ownership: CreationOwnership) -> bool {
        match self {
            Self::Tensorlake => ownership == CreationOwnership::Standalone,
            Self::Podman => true,
        }
    }

    /// An unavailable status channel must not take running Tensorlake hosts
    /// offline. Podman's status and exec both depend on the place-host route.
    pub fn when_status_unanswered(self) -> WhenStatusUnanswered {
        match self {
            Self::Tensorlake => WhenStatusUnanswered::DialAnyway,
            Self::Podman => WhenStatusUnanswered::RetryLater,
        }
    }

    /// Whether the helm may ask for the machine's status before setup has
    /// recorded where Farhelm is installed in it. No answer permits a dial then
    /// (R-W601X). Tensorlake can suspend such a sandbox, and only a check shows
    /// that it needs a Resume first. Checking a container has no such use: one
    /// found stopped would be started, although nothing in it can connect.
    pub fn checks_status_before_installation(self) -> bool {
        match self {
            Self::Tensorlake => true,
            Self::Podman => false,
        }
    }

    /// Whether the helm may try one automatic start per stopped episode (R-JXX48).
    /// A status check must never start billing for a sandbox.
    pub fn on_stopped(self) -> StoppedStartPolicy {
        match self {
            Self::Tensorlake => StoppedStartPolicy::ManualResume,
            Self::Podman => StoppedStartPolicy::AutoStartOnce,
        }
    }
}

/// What the helm may do on observing Stopped. This policy doesn't apply to Suspended (R-JXX48).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoppedStartPolicy {
    /// Leave the machine stopped until the user requests a resume.
    ManualResume,
    /// Start it without being asked, once. The Stopped answer came through the
    /// same route a start takes, so it already shows that a start can be tried.
    AutoStartOnce,
}

/// Captured fresh-machine intent, independent of the installation it creates.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum LaunchTarget {
    Environment { recipe: String, place: Place },
}

impl LaunchTarget {
    /// The selected catalog name remains explicit even when it was removed.
    pub fn recipe(&self) -> &str {
        match self {
            Self::Environment { recipe, .. } => recipe,
        }
    }

    /// The selected place outlives the disposable environment created there.
    pub fn place(&self) -> Place {
        match self {
            Self::Environment { place, .. } => *place,
        }
    }

    /// Provider selection follows the captured place.
    pub fn provider(&self) -> ProviderKind {
        self.place().provider()
    }
}

/// Keep ownership explicit because the same place can offer different
/// work for each owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CreationOwnership {
    Session,
    Standalone,
}

/// The facts the user authorizes. A cache hit changes the estimated work
/// but never the permission to start a build or to renew an installation.
/// Keep this comparable with the scope at admission (R-623VR).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreationScope {
    pub recipe: String,
    pub place: Place,
    pub ownership: CreationOwnership,
    /// Also bounds a preparer's CPU, memory and disk. A smaller source can
    /// be replaced by a larger one as long as it still fits.
    pub size: Option<crate::recipes::RecipeSize>,
    /// Covers creation and the permitted work below. It puts no bound on
    /// elapsed time or total charges.
    pub billed: bool,
    pub allow_build: bool,
    pub allow_prepare: bool,
}

impl CreationScope {
    /// For a supported placement, apply the provider's creation policy to
    /// the offered allocation. A stored size can be dormant at this place.
    /// Checking base compatibility and prerequisites belongs to admission.
    pub fn new(
        recipe: &str,
        place: Place,
        ownership: CreationOwnership,
        size: Option<crate::recipes::RecipeSize>,
    ) -> Self {
        let provider = place.provider();
        Self {
            recipe: recipe.to_owned(),
            place,
            ownership,
            size: place.creation_size(size),
            billed: provider.running_cost() == RunningCost::BilledWhileRunning,
            allow_build: provider.allows_creation_build(ownership),
            allow_prepare: true,
        }
    }
}

/// A local estimate for one way of using a recipe. Only the scope travels
/// back with an answer. A skip carries no answer (R-623VR).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreationProposal {
    pub scope: CreationScope,
    /// A saved opt-out for a provider that asks. An unbilled launch needs
    /// neither the question nor a skip.
    pub skip_authorized: bool,
    pub needs_build: bool,
    pub needs_prepare: bool,
    /// First unmet prerequisite, independent of failures of earlier jobs.
    pub unavailable_reason: Option<String>,
    /// Raw values for rendering a duplicate-ID prerequisite. Only the
    /// scope goes back to the helm when the user answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicate_identity: Option<crate::ui_channel::DuplicateIdentityRefusal>,
}

/// A software build and a lazy installation can run independently. Keep both
/// outcomes and the snapshots they left behind, even on an unavailable account.
/// The catalog's snapshot fields carry these same values.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TensorlakeRecipeDetails {
    pub snapshot: Option<crate::recipes::SnapshotView>,
    pub build: crate::recipes::BuildView,
    pub prepared: Option<crate::recipes::PreparedSnapshotView>,
    pub preparation: crate::recipes::PrepareView,
}

/// The account has two separate jobs. Podman's one job and image ages fit
/// the shared fields, so a host row needs no snapshot payload, only what those
/// fields cannot say.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "provider", rename_all = "snake_case")]
pub enum RecipePlaceDetails {
    Tensorlake(Box<TensorlakeRecipeDetails>),
    Podman {
        /// The recipe's base or packages differ from what this host's image
        /// was built with, and a rebuild there would apply them. The image
        /// stays usable: new containers keep starting from it.
        ///
        /// False without an image, and while the recipe's base cannot run in
        /// containers, since no rebuild could apply the change then. The order
        /// of the packages is no difference.
        #[serde(default)]
        changed_since_built: bool,
        /// Claude Code as reported when the software image was built.
        /// Read this alongside the software build time (R-Y8CT1).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        claude_version: Option<String>,
        /// Codex from the same build. Either version can be missing.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        codex_version: Option<String>,
    },
}

/// Readiness projected from recorded per-place state and the shared build registry.
/// Timestamps use epoch seconds. Only the account exposes snapshot IDs, as in
/// the catalog. Installation paths stay private for every provider.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipePlaceView {
    pub recipe: String,
    pub place: Place,
    /// History can outlive support for a place. Such rows have no proposals.
    #[serde(default)]
    pub creation: Vec<CreationProposal>,
    pub details: RecipePlaceDetails,
    /// Freshness at the last read. Availability and support for the current
    /// recipe base are separate conditions for using the artifact.
    pub ready: bool,
    pub building: bool,
    /// Build failure, interrupted or incomplete work, or artifact freshness.
    /// None of these expresses place availability.
    pub reason: Option<String>,
    /// The provider reports this place unavailable. This can coexist with a
    /// failure, unfinished work or a freshness message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable_reason: Option<String>,
    /// Describes only `unavailable_reason`. The image's own `reason` can
    /// still report a separate build failure or stale artifact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicate_identity: Option<crate::ui_channel::DuplicateIdentityRefusal>,
    pub built_at: Option<i64>,
    pub prepared_at: Option<i64>,
    pub step: Option<String>,
    pub cleanup_pending: bool,
}

impl RecipePlaceView {
    /// Never substitute a standalone offer when a session cannot use a recipe.
    pub fn proposal(&self, ownership: CreationOwnership) -> Option<&CreationProposal> {
        self.creation
            .iter()
            .find(|offer| offer.scope.ownership == ownership)
    }

    /// The key the recipe places collection files this entry under (see
    /// `ui_channel::Collection::RecipePlaces`): the recipe's name, `:`, then
    /// [`Place::key`]. A recipe name never holds a `:` (`check_recipe_name`),
    /// so two (recipe, place) pairs never share a key.
    pub fn key(recipe: &str, place: Place) -> String {
        format!("{recipe}:{}", place.key())
    }
}

/// Evidence about compute on this registered machine. A stopped machine
/// can still have associated costs, e.g. for stored snapshots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnvironmentRunningState {
    /// The supervisor is connected or the provider reports Running.
    Running,
    /// The machine could be running, including during creation or deletion.
    Uncertain,
    /// No evidence of creation or setup, or the provider confirmed the machine is
    /// suspended, stopped or gone.
    NotRunning,
}

/// Owned-resource presentation and fresh Clone intent share one target.
/// Connection hooks project their health independently of reachability.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvironmentHostView {
    pub name: String,
    #[serde(default)]
    pub place_name: Option<String>,
    pub target: LaunchTarget,
    pub running_state: EnvironmentRunningState,
    /// The latest provider check confirmed that this machine is gone
    /// (R-ER9V6). A stopped or suspended machine also reads as NotRunning.
    /// Omission says nothing about absence. This field is for display
    /// only (R-08DR0).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub confirmed_missing: bool,
    /// Size recorded at creation. Later recipe edits apply to new hosts only.
    pub size: Option<crate::recipes::RecipeSize>,
    /// Recipe forwards for the current connection, absent without a lease.
    #[serde(default)]
    pub tunnels: Option<TunnelView>,
    /// Setup has not recorded where Farhelm is installed on the machine. The
    /// helm then refuses to connect or to update it. For a sandbox, running
    /// setup again is what is left (R-RHMWC). A container has no setup of its
    /// own to run again (R-45WQF).
    ///
    /// It is read from the stored host, so it also holds after a restart, when
    /// no run is retained. It says nothing about work under way: it is true
    /// during a first setup or launch as well, whose listed run tells them
    /// apart.
    #[serde(default)]
    pub setup_unfinished: bool,
}

/// The reply of `GET /api/container-orphans`. An empty `containers` proves that
/// nothing is left behind only when `not_asked` is empty too.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContainerLeftoversView {
    pub containers: Vec<ContainerLeftoverView>,
    /// The container hosts this listing did not ask, in the hosts list's
    /// order. It says nothing about containers on them, so one that is missing
    /// from `containers` may still be there.
    pub not_asked: Vec<NotAskedHost>,
}

/// A container host that a leftover listing did not ask
/// ([`ContainerLeftoversView::not_asked`]). The ID matches it to a container's
/// `place`, since two hosts can have the same name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotAskedHost {
    pub id: i64,
    /// The host's display name, as the list shows it.
    pub name: String,
}

/// Cleanup identifies confirmed owned resources separately from their names.
/// Interrupted launches with a recorded host use ordinary whole-host removal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContainerLeftoverView {
    pub id: String,
    pub name: String,
    pub place: Place,
    pub role: String,
    pub host: Option<i64>,
    /// The recipe label at creation, even if that recipe no longer exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<String>,
    /// Podman's state at inspection. It can change while Delete waits for an answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Unix seconds, omitted when Podman gave no usable creation time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
}

/// The reply of `POST /api/hosts/{id}/forget-check`: whether a container host
/// that Remove refused can be forgotten with everything recorded there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForgetHostCheck {
    /// Absent when the machine can still be cleaned up, or when nothing needs
    /// the host any more. Remove is the way on in both cases.
    pub offer: Option<ForgetHostOffer>,
}

/// What a check found at a container host, and what forgetting it would drop.
/// The user's answer covers this and nothing else, so the app sends it back
/// ([`ForgetHostOffer::request`]) for the helm to compare.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForgetHostOffer {
    /// The host's entry as it was checked. Opaque to the app.
    pub entry: String,
    /// The SSH destination that was checked.
    pub destination: String,
    pub finding: GoneHostFinding,
    /// The helm has a machine and account to check a new address against.
    /// This is advice for the question only. The entry token already covers the claim.
    #[serde(default)]
    pub can_verify_new_address: bool,
    pub containers: Vec<ForgottenContainer>,
    /// Names of the recipes with images or helpers there.
    pub recipes: Vec<String>,
}

impl ForgetHostOffer {
    /// The confirmation of exactly this offer.
    pub fn request(&self) -> ForgetHostRequest {
        ForgetHostRequest {
            entry: self.entry.clone(),
            containers: self
                .containers
                .iter()
                .map(|container| container.name.clone())
                .collect(),
            recipes: self.recipes.clone(),
        }
    }
}

/// A container that would be forgotten. The exact resource name finds it on
/// the machine later, and `label` is what the hosts list calls it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForgottenContainer {
    pub name: String,
    pub label: String,
}

/// Why a container host cannot be cleaned up right now. None of these proves
/// that the machine is gone, so the question must not claim it. Reasons are
/// host text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GoneHostFinding {
    /// Nothing answered. The machine may only be switched off.
    NoAnswer { reason: String },
    /// Something answered and refused the sign-in, or its host key was not
    /// accepted. The check never asks for a password, so a host that needs one
    /// ends here too.
    SignInRefused { reason: String },
    /// Something answered without proving the recorded machine and account.
    Unconfirmed,
}

/// The body of `POST /api/hosts/{id}/forget`: what the question showed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForgetHostRequest {
    pub entry: String,
    pub containers: Vec<String>,
    pub recipes: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A client lacking an explicit answer must never infer absence from
    /// NotRunning. The view accepts additional fields, omits false and
    /// carries a positive answer alongside the same running state.
    #[test]
    fn confirmed_missing_is_optional_and_independent_of_running_state() {
        let mut wire = serde_json::json!({
            "name": "example",
            "target": {"kind":"environment", "recipe":"dev", "place":{"kind":"tensorlake_account"}},
            "running_state": "not_running",
            "another_optional_field": true
        });
        let mut view: EnvironmentHostView = serde_json::from_value(wire.clone()).unwrap();
        assert!(!view.confirmed_missing);
        assert!(
            serde_json::to_value(&view)
                .unwrap()
                .get("confirmed_missing")
                .is_none()
        );
        wire["confirmed_missing"] = false.into();
        assert_eq!(
            serde_json::from_value::<EnvironmentHostView>(wire.clone()).unwrap(),
            view
        );
        view.confirmed_missing = true;
        wire["confirmed_missing"] = true.into();
        assert_eq!(
            serde_json::from_value::<EnvironmentHostView>(wire).unwrap(),
            view
        );
        assert_eq!(
            serde_json::to_value(view).unwrap()["confirmed_missing"],
            true
        );
    }

    /// An older offer must still open the question without promising an
    /// address change the helm may have no way to verify.
    #[test]
    fn a_forget_offer_without_address_evidence_gives_no_hint() {
        let offer: ForgetHostOffer = serde_json::from_value(serde_json::json!({
            "entry": "token", "destination": "build.example",
            "finding": {"kind": "no_answer", "reason": "timed out"},
            "containers": [], "recipes": ["dev"]
        }))
        .unwrap();
        assert!(!offer.can_verify_new_address);
    }

    /// A template naming a place missing from this list is refused, and the
    /// launcher and the editor offer what is on it, so an incomplete list
    /// takes a provider away from the user. Specified: the account is there
    /// with no container host at all, every container host given is there in
    /// the order given, and nothing else is.
    #[test]
    fn every_place_is_the_account_and_each_container_host_in_order() {
        assert_eq!(Place::all(&[]), [Place::TensorlakeAccount]);
        assert_eq!(
            Place::all(&[7, 3]),
            [
                Place::TensorlakeAccount,
                Place::PodmanHost(7),
                Place::PodmanHost(3)
            ]
        );
    }

    /// A configuration import rewrites every stored place through this method, so a container template must
    /// follow its host to the destination's ID, an account place must never gain a host, and a host the import
    /// could not map must land on the never-assigned ID 0 rather than keep a source ID that may name an
    /// unrelated destination host (R-43XN2, R-YQD2C).
    #[test]
    fn remap_host_id_follows_the_map_and_parks_unmapped_hosts_on_zero() {
        let map = |host: i64| (host == 7).then_some(42);
        assert_eq!(
            Place::PodmanHost(7).remap_host_id(map),
            Place::PodmanHost(42)
        );
        assert_eq!(
            Place::PodmanHost(8).remap_host_id(map),
            Place::PodmanHost(0)
        );
        assert_eq!(
            Place::TensorlakeAccount
                .remap_host_id(|_| panic!("an account place has no host to map")),
            Place::TensorlakeAccount
        );
        // The wire spelling is unchanged by a remap: only the number moves.
        assert_eq!(
            serde_json::to_value(Place::PodmanHost(7).remap_host_id(map)).expect("encode"),
            serde_json::json!({"kind": "podman_host", "host": 42})
        );
    }
}
